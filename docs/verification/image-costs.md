# M4 image cost reproduction

Use an offline checkout, Rust 1.88.0 with the wasm32-unknown-unknown target,
Python 3 and, for the standalone Wasm comparison, Node 24.
[ADR 065](../decisions/065-image-costs.md) records the failures at
`fb96163`. Use `git show 8345fc9:docs/verification/image-costs.md`
for the old trap reproducer on that checkout. The current [admission policy](../decisions/068-image-admission.md)
requires local fallback instead. Neither experiment qualifies public input.

## Real document budget

Run `cargo test --locked --offline -p engine --lib image::` on a development
host or use the standalone [image suite](rendering.md#m3-image-decoding).
The mixed store case retains 128 MiB. Its sparse screens should
reach 15,999,999 and 16,000,000 pixels and reject 16,000,002. No factor
pair of 16,000,001 fits both axis limits. With four bytes left, reject
two pixels and a truncated one-pixel image, accept one complete pixel
and reject another. Check earlier indices and pixels after refusal.

## Native Wasmi host

Build the ordinary locked guest first. Run the [regression suite](../../crates/isolator/tests/image_admission.rs)
on Linux with the exact module embedded in the native host. The Mac
verification suite also runs these cases via `sh tests/isolated.sh`. Use one test
thread to avoid overlapping large allocations.

```sh
set -eu
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --locked --offline --release -p engine --lib image::
cargo test --locked --offline --release -p protocol --lib render::raster::
cargo test --locked --offline --release -p protocol --test raster_process
cargo test --locked --offline --release -p isolator --features embedded --test image_admission -- --test-threads=1
```

For each [synthetic solid](../../tests/protocol-images.py) at 4000 × 4000,
require native paint in the reference color. In a fresh guest require the
complete 156 × 72 frame to match the missing-resource control, including
both link targets, text, alt text, later PNG and every hit rectangle.
Check the 500 × 500 PNG, 240 × 240 JPEG and 510 × 510 GIF still paint
individually. Two distinct 300 × 300 GIFs and a repeat must paint, while
a third name for the same bytes must fall back. Remove the first GIF's
trailer and verify that the second name still paints and the third still
falls back. Repeat the mixed 128 MiB case. Unit checks use remaining
balances just below, at and above the work and screen charges, including
a malformed trailer.

For scan-based charges, run the [progressive JPEG checks](rendering.md#progressive-jpeg)
separately against the same guest.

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
from runpy import run_path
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

samples = run_path("tests/protocol-images.py")
gray, red = samples["gray"], samples["red"]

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
The three full solids now have no alt text in this control and should
return white frames. A trap fails the check. The ordinary host collapses
interpreter traps into one error, so check the interpreter error separately
before attributing a new failure to fuel.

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
use isolator::serve;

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
    check(raster!("large_png").unwrap(), &[]);
    check(raster!("png").unwrap(), &[(0, png)]);
    check(raster!("large_jpg").unwrap(), &[]);
    check(raster!("jpg").unwrap(), &[(0, jpg)]);
    check(raster!("large_gif").unwrap(), &[]);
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
console.log("All ten frames matched, including three large-image fallbacks.");
JS
```
