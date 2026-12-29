# Rendering and compatibility

## Public text and links

Run `cargo test --offline --locked -p engine --lib` and check the [link selectors](../../crates/engine/src/css/selector/links.rs), sans-serif fallback, advances, masks and mixed inline joins. Verify the [original assets](../../tests/fixtures/SHA256SUMS) and [four sans-serif faces](../../tests/fixtures/SANS-SHA256SUMS) separately. Compare the same public page at equal viewport widths.

## M3 image decoding

Run `shasum -a 256 -c tests/fixtures/SHA256SUMS` and
`cargo test --locked -p engine --lib image::` at the repository root.
Run `cargo test --locked --offline -p inflate` for shared codec tests including
the Huffman checks and [gzip vectors](../../crates/inflate/tests/gzip.rs).
To verify image decoding without Cargo, run

```sh
mkdir -p target
rustc --edition 2024 -O --crate-name inflate --crate-type lib crates/inflate/src/lib.rs -o target/libinflate.rlib
(cd crates/engine/src && printf 'pub mod image;\n' | rustc --edition 2024 --extern inflate=../../../target/libinflate.rlib --test -O -o ../../../target/standalone-image-tests -)
./target/standalone-image-tests
```

Both patterns are original project test data with no third-party content or
separate license. Pillow 10.2.0 encoded the initial synthetic RGB matrices.
The PNG is 120 × 60 with three solid 20-row bands, RGB (239,106,68),
(249,200,78) and (30,118,138) from the top. Require exact opaque RGBA for
every pixel. The 90 × 60 baseline JPEG reverses the order (quality 95,
no chroma subsampling). The decoder checks describe its expected pixels below.

Exercise all five PNG filters, transparency, invalid chunks, checksums,
truncation, bad codes and compressed output shorter or longer than declared.
Check failure leaves the prior index valid and budgets unchanged. The
seeded PNG test checks accounting. The [mixed-format case](image-costs.md)
fills the full store and the separate interpreter checks exercise the
fixed fuel limit. R4 layout, painting, navigation cancellation and S3
peak memory require separate integration checks.

## Preferred aspect ratios

Follow [image fitting](#image-fitting) and run
`cargo test --locked --offline -p engine --test aspect_ratio --test margin_joining`.
[Layout cases](../../crates/engine/tests/aspect_ratio.rs) cover decoded and
missing images, padding, content floors, percentage descendants and
box limits. [Controls](../../crates/engine/tests/aspect_ratio/controls.rs)
check malformed values, extreme dimensions, margin separation and link
geometry. For the [guest](../../crates/isolator/tests/image_fitting.rs),
compare the entire native packet and the following link at two offsets
for a forced square, an automatic fallback and a missing resource.

## Image fitting

Use the two pinned pattern fixtures and the ordinary renderer.

```sh
cargo test --locked --offline -p engine --test image_fitting --test box_limits --test basic_transforms
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --locked --offline --release -p isolator --features embedded --test image_fitting --test image_admission -- --test-threads=1
```

[Native samples](../../crates/engine/tests/image_fitting.rs) must agree
pixel by pixel with the decoded PNG. [Placement cases](../../crates/engine/tests/image_fitting/placement.rs)
use the GIF to distinguish left, center, right and transparency. Check
clipping, inheritance, zoom, malformed values, cancellation and recovery.
[Guest replies](../../crates/isolator/tests/image_fitting.rs) must equal
native replies with all four style masks and both scroll offsets. The
crop may change, while the link must keep the entire content area.
Require the three index cases around the 32-bit limit to refuse
absent images. Run `cargo test --locked --offline -p engine --test rounded_borders`
to confirm the 112-byte display item bound. Repeat the two
[paint checks](../decisions/071-paint-checkpoint.md).

## Local image codecs

Use `sh tests/local-codecs/run.sh` on the offline Linux and Apple
Silicon hosts with pinned Rust 1.88.0. Check the [input list](../../tests/local-codecs/inputs.txt)
before building the signed helper. The checked-in lossless controls
are encodings of the existing [three stripes](../../tests/fixtures/pattern.png).
They were prepared on the Mac with the following commands in a private
temporary directory, using the original PNG as input.

```sh
cwebp -quiet -lossless -exact pattern.png -o pattern.webp
avifenc -j 1 -l -s 8 -y 444 -d 8 --cicp 1/13/0 -r full pattern.png pattern.avif
```

Both hosts check the Rust store, rejected headers and lengths, synthetic
RGBA, the scaled image, a clipped band and the link boundary. On the
Mac require the [two real decoders](../decisions/225-local-codecs.md)
to match all 28,800 PNG bytes before and after wrong format, empty,
short header, truncated data and overlong input. Each profile uses
fresh processes. The Linux controls exercise no native codec.

## Packed PNG

Use Rust 1.88.0 with wasm32-unknown-unknown installed and all dependencies
cached. Build the release guest once. Repeat the following test commands with
`--release` for the native binaries. The [paint checks](../decisions/071-paint-checkpoint.md)
must use their original pauses.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --locked --offline -p engine --lib image:: -- --test-threads=1
cargo test --locked --offline -p isolator --features embedded --test packed_png -- --test-threads=1
cargo test --locked --offline -p isolator --features embedded --test image_admission -- solid_png dense_images_near_the_estimate_still_paint --exact --test-threads=1
cargo test --locked --offline -p isolator --lib --features paint-checkpoint -- --test-threads=1 --nocapture
```

The [decoder vectors](../../crates/engine/src/image/png/tests/packed.rs)
check all six depth and color combinations before layout. Inspect every
RGBA byte, including the color under zero alpha. In the five-filter grid,
Up adds 0x81 to 0xbf. The byte wraps to 0x40. Dropping the padding before
addition changes the last visible sample. Check early dimension and work
refusal, bad palette and key data, invalid filters and short or surplus
streams. Failed frames must leave earlier pixels and remaining space intact.

The [replay](../../crates/isolator/tests/packed_png.rs) uses synthetic
zlib streams. Require a 5 × 3 v2 raster with alternating white and black,
a palette row with half-green over white, then a gray row with a transparent
key. Read the last two rows again as a v4 window. Compare complete native
and interpreted replies for each request.

In a separate v2 request, the 2,000 × 1,043 black image has 251 bytes
per filtered row. Its private ancillary chunk varies by one byte on
either side of 351 total encoded bytes. Require a black native pixel
in all three cases. The guest must paint at 262,143 and 262,144 units
and leave white at 262,145. Repeat the [existing controls](image-costs.md#native-wasmi-host)
for the large 8-bit PNG and dense images near the work limit.

## GIF calibration

Run the [GIF checks](#gif-selection) and verify that the 11 static
cases in `tests` and `code_tests` still run. The original
[pattern.gif](../../tests/fixtures/pattern.gif) is project test data with no third-party material or separate license. Its
[checksum](../../tests/fixtures/SHA256SUMS) pins a 4×3 GIF89a image. Read rows
as `RGB.`, `GB.R`, `B.RG` with opaque full-intensity primaries and transparent
black dots. The hand-packed LZW codes are 4, 0, 1, 2 at three bits then
3, 7, 3, 0, 8, 6, 5 at four bits, least significant bit first.
Verify the screen dimensions and exact channels before layout. Synthetic
cases cover clipped or empty rectangles, both palettes, pass order, extensions,
dictionary limits, malformed streams, truncation and remaining RGBA bytes.

## GIF selection

Use the cached Rust 1.88.0 toolchain with the wasm32 target. Start with
an empty local target directory. Build the ordinary release guest once
with the [renderer flags](../../tests/build-renderer.sh). Keep the
[checkpoint](../decisions/071-paint-checkpoint.md) unchanged.

```sh
export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$PWD/target"
nice -n 12 cargo rustc --locked --offline -p render-module --release --target wasm32-unknown-unknown -- -C link-arg=--max-memory=201326592
export BROWSER_RENDER_MODULE="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/render_module.wasm"
for profile in dev release; do
    nice -n 12 cargo test --locked --offline --profile "$profile" -p engine --lib -- image::gif:: image::tests:: --test-threads=1
    nice -n 12 cargo clippy --locked --offline --profile "$profile" -p engine --lib --tests -- -D warnings
    nice -n 12 cargo test --locked --offline --profile "$profile" -p isolator --features paint-checkpoint --lib checkpoint:: -- --test-threads=1 --nocapture
    nice -n 12 cargo test --locked --offline --profile "$profile" -p isolator --features embedded --test image_admission -- solid_gif dense_images_near_the_estimate_still_paint cache_hits_are_free_but_aliases_share_the_work_budget sparse_screens_still_reach_the_full_store_with_mixed_codecs --exact --test-threads=1
done
```

The [authored files](../../crates/engine/src/image/gif/frame_tests.rs)
use fixed palettes, graphic controls and hand-packed literals. Compare
whole screens by index and at delay and loop boundaries, including the
largest elapsed value. Check that an invalid tail fails selection while
ordinary admission counts only the first rectangle. Reject every truncated
prefix and [malformed later stream](../../crates/engine/src/image/gif/frame_tests/validation.rs).

The [limits](../../crates/engine/src/image/gif/frame_tests/limits.rs)
include 255, 256 and 257 frames. Fixed nine-bit runs fill 1,999 rows
of 8,000 pixels and another 7,999 overlapping pixels. Add single pixels
to reach and exceed 16 million indices. A separate invalid first stream
must yield the cumulative limit error only above that boundary.
These synthetic files use project-authored bytes and need no external
decoder or network. Keep the guest checks separate from native samples.

## Baseline JPEG component (R4 and S3)

With the image store, JPEG dispatch and pinned `pattern.jpg` in place, run
`cargo test --locked -p engine image::jpeg` and repeat with `--release`.
Check that the [JPEG tests](../../crates/engine/src/image/jpeg/tests.rs)
actually ran. Compare all 90×60 RGBA pixels exactly. Row 19 uses the direct
cosine result documented in the test. The hand-coded scans cover grayscale,
subsampling, clipping, padding and restart markers. Verify that truncated,
unsupported and over-budget frames never yield partial pixels. Check store
accounting and layout separately after integration.

## Progressive JPEG

Use Rust 1.88.0 with wasm32-unknown-unknown and a cached lockfile. The
[decoder tests](../../crates/engine/src/image/jpeg/progressive_tests.rs)
and [guest tests](../../crates/isolator/tests/progressive_jpeg.rs)
read committed byte strings. No encoder is needed to run them.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
for flag in "" --release; do
    nice -n 12 cargo test --offline --locked $flag -p engine --lib image::jpeg -- --test-threads=1
    nice -n 12 cargo test --offline --locked $flag -p protocol --lib render::raster::admission -- --test-threads=1
    nice -n 12 cargo test --offline --locked $flag -p isolator --features paint-checkpoint --lib --test progressive_jpeg --no-fail-fast -- --test-threads=1 --nocapture
    nice -n 12 cargo test --offline --locked $flag -p isolator --features embedded --test image_admission -- solid_jpeg dense_images_near_the_estimate_still_paint --exact --test-threads=1
    nice -n 12 cargo clippy --offline --locked $flag -p engine --lib --tests -- -D warnings
    nice -n 12 cargo clippy --offline --locked $flag -p isolator --features paint-checkpoint --lib --test progressive_jpeg -- -D warnings
done
```

The six [synthetic images](../../crates/engine/src/image/jpeg/fixtures)
are pairs of baseline and progressive encodings. Pillow 10.2.0 with
libjpeg-turbo 2.1.5 encoded 19 × 17 pixels in row order at quality 87.
Take each expression modulo 256 with x and y starting at zero.
Use 17x + 43y + 9xy for grayscale and red, 9x + 21y for green and
12y − 35x for blue. Use subsampling 0 for gray and color and 2 for
subsampled. Compare every RGBA byte to the corresponding baseline to
hold IDCT rounding and chroma replication constant. Independently check
the first pixel against Pillow RGB values (4, 4, 4), (4, 0, 18) and
(4, 0, 94). Require block charges 63, 153 and 124 respectively.

Check invalid band order, refinement gaps, missing scans, entropy padding,
end-of-band runs, signed corrections, excessive coefficients and every
truncated prefix of the 4:2:0 file. Refuse excess scans, scratch and
cumulative work before expansion. At the large valid header boundaries
the admission callback declines the image deliberately to avoid allocation.

Compare all native and guest reply bytes for a 19 × 51 v2 raster and a
v4 window starting 30 rows down. Six separate 4:4:4 names cost 153 blocks
each. Vary an ignored comment by one byte. At 262,143 and 262,144 units
the entire guest image stack must match native. At 262,145 only the last
image must fall back. Report both fixed [paint observations](../decisions/071-paint-checkpoint.md)
separately without adjusting their pauses.

## M3 style reproduction

Run `cargo test --locked -p engine css:: --lib` for R3. Synthetic HTML and CSS
in [cascade](../../crates/engine/src/css/tests.rs),
[typography](../../crates/engine/src/css/typography_tests.rs) and
[box](../../crates/engine/src/css/box_tests.rs) tests exercise the computed
map without font measurement, disk resources or network access. Geometry and
pixel checks remain separate.

## Offline form paint

Follow [ADR 210](../decisions/210-form-paint.md),
[ADR 259](../decisions/259-form-boxes.md) and the
[authored controls](../../tests/compat/form_paint.md). Use one job
and the same optimized guest on both host profiles.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
shasum -a 256 -c crates/script/fixtures/SHA256SUMS
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
for flag in '' --release; do
    nice -n 12 cargo test --offline --locked $flag -p engine --lib -- styled:: css:: --test-threads=1 --quiet
    nice -n 12 cargo test --offline --locked $flag -p engine --test form_boxes --test form_paint --test box_sizing --test wpt --no-fail-fast -- --test-threads=1 --nocapture
    nice -n 12 cargo test --offline --locked $flag -p isolator --features paint-checkpoint --test page_details --test form_paint --test box_sizing --lib --no-fail-fast -- --test-threads=1 --nocapture
    nice -n 12 cargo test --offline --locked $flag -p script --test worker --test timer_turns --no-fail-fast -- --test-threads=1 --nocapture
done
nice -n 12 cargo clippy --offline --locked -p engine --lib --test form_boxes --test form_paint --test box_sizing --test wpt -- -D warnings
nice -n 12 cargo clippy --offline --locked -p isolator --features paint-checkpoint --test page_details --lib --test form_paint --test box_sizing -- -D warnings
nice -n 12 cargo clippy --offline --locked -p script --bin script-worker --test worker --test timer_turns -- -D warnings
```

Require the unchanged [MDN fixtures](script.md#mdn-prevent-default),
timer and session checks. Record both [checkpoint](../decisions/071-paint-checkpoint.md)
results, including any diagnostic on failure. Do not adjust either
observation in this slice. The separate signed supervisor needs a Mac.

## Cascade costs

For [ADR 206](../decisions/206-cascade.md), run the [two-tree
comparison](../../benchmarks/cascade.md#reproduction) and the controls
below from the checkout supplying the probe. Use cached dependencies
and Rust 1.88.0. Keep one job at nice level 12 and run both host
profiles with the same optimized guest.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 RUST_TEST_THREADS=1
sha256sum -c tests/wpt/SHA256SUMS
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
sha256sum "$BROWSER_RENDER_MODULE"
for flag in '' --release; do
    nice -n 12 cargo test --offline --locked $flag -p engine --lib css:: -- --nocapture
    nice -n 12 cargo test --offline --locked $flag -p engine --test media_width --test attributes --test structural --test selector_lists --test wpt --example viewport-alloc --no-fail-fast -- --nocapture
    nice -n 12 cargo clippy --offline --locked $flag -p engine --lib --tests --example viewport-alloc -- -D warnings
    nice -n 12 cargo test --offline --locked $flag -p isolator --features paint-checkpoint --test media_width --test attributes --test structural --test selector_lists --lib --no-fail-fast -- --nocapture
done
python3 -B benchmarks/test_paint_work.py
python3 -B benchmarks/test_cascade.py
nice -n 12 sh tests/single-engine.sh
python3 tests/documentation.py
git diff --cached --check
```

Check no stale matches across siblings, maximum matching specificity,
repeated classes, inline variables and both importance levels. Require
the same extra allocation requests and bytes above an empty sheet for
8 and 8,192 identical single-class matches. Check the [media controls](#screen-width-queries),
all four guest masks, discovery names, hit edges and frames separately
from the [pinned observations](../../tests/wpt/README.md#combined-observations).
Report both original paint samples even on failure. Preserve all limits.

## Screen width queries

Run both native profiles and use one rebuilt release guest for the
two original paint observations. Use cached dependencies on Linux.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
sha256sum "$BROWSER_RENDER_MODULE"
for flag in '' --release; do
    nice -n 12 cargo test --offline --locked $flag -p engine --lib css:: -- --test-threads=1 --nocapture
    nice -n 12 cargo test --offline --locked $flag -p engine --test media_width --example viewport-alloc --no-fail-fast -- --test-threads=1 --nocapture
    nice -n 12 cargo clippy --offline --locked $flag -p engine --lib --tests --example viewport-alloc -- -D warnings
    nice -n 12 cargo test --offline --locked $flag -p isolator --features paint-checkpoint --lib -- --test-threads=1 --nocapture
done
```

Check the [48 archive cases](../../tests/compat/media_width.md), native
reading rail, legacy recovery, blocked lookups and four inline policies.
At 8 and 8,192 list items require identical ordinary maps and allocation
requests through both APIs. A matching two-level query must yield the
same map and add the same call and byte counts at both sizes. Keep the
64-bit ceilings for Computed, Declaration and Specified at 232, 176
and 592 bytes. Record the [fixed pauses](../decisions/071-paint-checkpoint.md)
separately, including failures and any diagnostic pair. Neither pause
exercises the new API in this engine-only change.

## Font cascade storage

For [ADR 226](../decisions/226-font-cascade-cost.md), run the
[bundled face checks](#bundled-faces) below, adding `--test media_width`
to the isolator integration test and Clippy commands in both profiles.
Keep both paint diagnostics independent. The CSS tests must distinguish
a zero width from an unresolved inner container, fit each 64-bit
ancestor into 72 bytes, borrow lowercase family keys and keep the
same six-word rule buffer through forward references and media rules.
Repeat the [fresh pass comparison](../../benchmarks/cascade.md#work-and-comparison)
with the same fixtures and one offline build job per tree.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
nice -n 12 taskset -c 2 sh benchmarks/cascade.sh dda7541 HEAD
python3 -B benchmarks/test_paint_work.py
python3 -B benchmarks/test_cascade.py
```

On Linux require eight equal streams totaling 180,243,611 bytes in
each capture and identical allocation reports across captures. Compare
counts and requested bytes for each width. Report the paired timing
medians and dispersion separately from allocations.

## Bundled faces

Use the [48 authored bodies and controls](../../tests/compat/bundled_faces.md)
for [ADR 221](../decisions/221-bundled-faces.md). Keep the pinned
denominator separate. On Linux x86-64 with a fresh local target and
cached dependencies run both profiles against one release guest.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
sha256sum -c tests/fixtures/SHA256SUMS
sha256sum -c tests/wpt/SHA256SUMS
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
for profile in dev release; do
    nice -n 12 cargo test --profile "$profile" --locked --offline -p engine --lib -- css:: paint:: font:: scene_storage_fits inline_controls_fit --test-threads=1 --nocapture
    nice -n 12 cargo test --profile "$profile" --locked --offline -p engine --test bundled_faces --test font_shorthand --test media_width --test wpt --example viewport-alloc --no-fail-fast -- --test-threads=1 --nocapture
    nice -n 12 cargo test --profile "$profile" --locked --offline -p engine --test rounded_borders ordinary_display_items_retain_their_storage -- --nocapture
    nice -n 12 cargo test --profile "$profile" --locked --offline -p isolator --features embedded --test bundled_faces --test font_shorthand --no-fail-fast -- --test-threads=1 --nocapture
    nice -n 12 cargo test --profile "$profile" --locked --offline -p isolator --features paint-checkpoint --lib -- --test-threads=1 --nocapture
    nice -n 12 cargo clippy --profile "$profile" --offline --locked -p engine --lib --test bundled_faces --test font_shorthand --test wpt --test media_width --test rounded_borders --example viewport-alloc -- -D warnings
    nice -n 12 cargo clippy --profile "$profile" --offline --locked -p isolator --features paint-checkpoint --lib --test bundled_faces --test font_shorthand -- -D warnings
done
```

Require 232 bytes or less per computed style, 176 per declaration,
592 per specified style and 112 per item. Report any failure of the
[original pauses](../decisions/071-paint-checkpoint.md) and both
diagnostic observations separately. Keep the positions and limits
unchanged and repeat even a failed check in the second profile.

## Font shorthand

Run the [48 original cases](../../tests/compat/font_shorthand.md)
and five native controls separately from the pinned corpus and earlier
local cases. Check both profiles against the same release guest. Require
the full response, content height, all pixels and all destinations for
each of the four masks. Use Rust 1.88.0 and cached dependencies with a
single build job. On Linux run the builds under `nice -n 12`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
for flag in '' --release; do
    cargo test --offline --locked $flag -p engine --test font_shorthand -- --nocapture
    cargo test --offline --locked $flag -p engine --lib -- css:: --nocapture
    cargo test --offline --locked $flag -p engine --test wpt --example viewport-alloc -- --test-threads=1 --nocapture
    cargo test --offline --locked $flag -p isolator --features embedded --test font_shorthand -- --test-threads=1
    cargo test --offline --locked $flag -p isolator --features paint-checkpoint --lib -- --test-threads=1 --nocapture
done
```

Record both [fixed paint observations](../decisions/071-paint-checkpoint.md)
including any failed attempt and diagnostic pair. Keep the original
positions and run the other profile even on failure.

## Block overflow

Use the [24 authored cases and explicit rectangles](../../tests/compat/overflow_scroll.md)
on Linux. Run with the cached Rust 1.88.0 toolchain. Use a single release
guest with both hosts. Record both fixed paint observations separately
from the 18 band replies. Keep the original diagnostics and ceilings
even on failure.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
sha256sum -c tests/wpt/SHA256SUMS
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
sha256sum "$BROWSER_RENDER_MODULE"
for flag in '' --release; do
    nice -n 12 cargo test --offline --locked $flag -p engine --lib -- css:: styled:: --test-threads=1
    nice -n 12 cargo test --offline --locked $flag -p engine --test overflow_scroll --test gradients --test wpt --example viewport-alloc --no-fail-fast -- --test-threads=1 --nocapture
    nice -n 12 cargo test --offline --locked $flag -p isolator --features paint-checkpoint --lib --test overflow_scroll --no-fail-fast -- --test-threads=1 --nocapture
    nice -n 12 cargo clippy --offline --locked $flag -p engine --lib --tests --example viewport-alloc -- -D warnings
    nice -n 12 cargo clippy --offline --locked $flag -p isolator --features paint-checkpoint --lib --test overflow_scroll -- -D warnings
done
```

Check nonfinite and stale requests, transparent hit surfaces, sibling
height, nested ports, gradient origins and exact cancellation recovery.
Require unchanged 232, 176 and 592 byte style ceilings and all
[592 pinned observations](../../tests/wpt/README.md#combined-observations).

## Basic block transforms

Use [ADR 213](../decisions/213-basic-transforms.md) and the
[fixed matrix](../../tests/compat/basic_transforms.md). Require 36
matches with zero failures and skips. Count the 592 pinned observations
separately. Rebuild the same release guest for the two host profiles.
Check all four masks, exact bands and font limits on both axes.
Keep both [paint observations](../decisions/071-paint-checkpoint.md)
unchanged. Record each diagnostic and continue to the second profile
even if the first fails.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
for flag in '' --release; do
    nice -n 12 cargo test --offline --locked $flag -p engine --test basic_transforms --test gradients --test wpt --no-fail-fast -- --nocapture --test-threads=1
    nice -n 12 cargo test --offline --locked $flag -p engine --lib -- css:: styled:: paint:: --nocapture --test-threads=1
    nice -n 12 cargo test --offline --locked $flag -p engine --example viewport-alloc -- --test-threads=1
    nice -n 12 cargo test --offline --locked $flag -p browser --lib -- bridge:: --test-threads=1
    nice -n 12 cargo clippy --offline --locked $flag -p engine --lib --test basic_transforms --test gradients --test wpt -- -D warnings
    nice -n 12 cargo clippy --offline --locked $flag -p isolator --features paint-checkpoint --lib --test basic_transforms --test gradients -- -D warnings
    nice -n 12 cargo clippy --offline --locked $flag -p browser --lib -- -D warnings
    nice -n 12 cargo test --offline --locked $flag -p isolator --features paint-checkpoint --lib --test basic_transforms --test gradients --no-fail-fast -- --nocapture --test-threads=1
done
```

## Rounded borders

Check [the 24 first-row comparisons](../../tests/compat/rounded_borders.md)
and the clipped hit regions in both host profiles. Compare every
pixel center of a ring with the squared-distance reference at scale
one and two. Retain the display-item and style size limits.

```sh
cargo test --offline --locked -p engine --test rounded_borders --test gradients --test variable_edges -- --nocapture
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p isolator --features embedded --test rounded_borders --test gradients -- --test-threads=1
cargo test --offline --locked -p protocol --test page_window --test page_wire
```

## Gradient backgrounds

Use [the pixel table](../../tests/compat/gradients.md) with the
pinned Rust toolchain. Repeat the test commands with `--release`.
Require both directions on each axis, transparent interpolation,
cancellation and exact recovery. Check every link boundary under each
style mask and scroll offset. Require no names in image discovery.

```sh
cargo test --offline --locked -p engine --test gradients --test variable_edges --test wpt -- --nocapture
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p isolator --features embedded --test gradients -- --test-threads=1
```

## Variable box values

Verify the [native pairs and independent pixel table](../../tests/compat/variable_edges.md).
Run both test commands again with `--release`. Use Rust 1.88.0 and the
same pinned release module for both host profiles.

```sh
cargo test --offline --locked -p engine --test variable_edges --test logical_edges --test box_sizing --test hsl --test wpt -- --nocapture
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p isolator --features embedded --test variable_edges --test logical_edges -- --test-threads=1
```

The [additional controls](../../crates/engine/tests/variable_edges/limits.rs)
check 31–33 terms, 127–129 expanded components, malformed operators,
numeric tokens beside units and unknown longhands. Require no effect
from unsupported names and no partial application of an invalid pair.

## Local page patterns

Run the [1,585 original cases](../../tests/compat/README.md) separately
from the pinned observations. Require 48 attribute, 24 box sizing,
24 text alignment, 12 page pattern, 48 structural, 48 HSL, 24 emergency
break, 12 directory, 48 selector list, 48 font shorthand, 48 logical
edge, 48 media width, 48 variable box, 24 form, 32 gradient, 24 rounded corner, 24 overflow, 36 transform,
32 sticky, 48 bundled font, 72 box limit, 48 text spacing and 78 table
99 flex, 107 grid, 35 generated content, 55 effect, 60 default, 36 tree and 32 foreign matches with no omissions. For the directory,
check the [literal suffix and both hit edges](../../tests/compat/directory.md)
and the guest's six-digit link under every style policy. Check
the two-width geometry and all four mask boundaries against that
matrix. The link starts at its first visible pixel and stops before
the right edge. Check the one half-pixel negative control too.

```sh
cargo test --locked --offline -p engine --test attributes --test box_sizing --test text_align --test page_patterns --test structural --test hsl --test overflow_wrap --test directory --test selector_lists --test font_shorthand --test logical_edges --test media_width --test variable_edges --test form_paint --test gradients \
    --test rounded_borders --test overflow_scroll --test basic_transforms --test sticky_flow --test bundled_faces \
    --test box_limits --test text_spacing --test table_spans --test table_align --test table_borders --test flex_layout --test grid_tracks --test generated_content --test box_effects --test html_defaults --test html_tree --test foreign_content --test list_inline --test margin_joining --test beside_floats --test table_widths --test page_details -- --nocapture
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --locked --offline -p isolator --release --features embedded --test attributes --test box_sizing --test text_align --test page_patterns --test structural --test hsl --test overflow_wrap --test directory --test selector_lists --test font_shorthand --test logical_edges --test media_width --test variable_edges --test form_paint --test gradients \
    --test rounded_borders --test overflow_scroll --test basic_transforms --test sticky_flow --test bundled_faces \
    --test box_limits --test text_spacing --test table_spans --test flex_layout --test grid_tracks --test generated_content --test box_effects --test html_defaults --test html_tree --test foreign_content --test list_inline --test margin_joining --test beside_floats --test table_widths --test page_details -- --test-threads=1
```

Repeat engine tests with `--release` and guest tests without it. The
[serial isolation run](../../tests/isolated.sh) includes all 30 local
guest groups on the same release module as the other document tests.

Run the [five interaction checks](../../crates/engine/tests/mixed_effects.rs)
in both profiles. Require exact pixels at both scales, native link
ownership, clamped movement and matching text coordinates. These
additional comparisons do not increase the corpus count.

```sh
cargo test --offline --locked -p engine --test mixed_effects
cargo test --offline --locked --release -p engine --test mixed_effects
```

## Functional selector lists

Run the [48 selector rows](../../tests/compat/selector_lists.md) on Linux
with Rust 1.88.0. Run each test command again with `--release` using
the same release guest. Keep the attribute, structural and pinned
denominators separate.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
sha256sum -c tests/wpt/SHA256SUMS
sha256sum -c tests/fixtures/SHA256SUMS
nice -n 12 cargo test --offline --locked -p engine --lib css:: -- --nocapture
nice -n 12 cargo test --offline --locked -p engine --test selector_lists --test wpt --test structural --test attributes --example viewport-alloc --no-fail-fast -- --nocapture
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
nice -n 12 cargo test --offline --locked -p isolator --features paint-checkpoint --test selector_lists --lib --no-fail-fast -- --test-threads=1 --nocapture
nice -n 12 cargo clippy --offline --locked -p engine --lib --tests --example viewport-alloc -- -D warnings
nice -n 12 cargo clippy --offline --locked -p isolator --features paint-checkpoint --lib --test selector_lists -- -D warnings
```

Require [specificity and admission checks](../../crates/engine/src/css/selector/list_tests.rs)
at depths 3–5, 2,047–2,049 body bytes, 31–33 slots and 15–17 attribute
and child tests. Check both outer orders. For the edited links expect
widths 9/5, 9/9, 9/5 and 5/5 px in current order. Move x after y in the
third frame. Cancel before each successful paint, then check both sides
of the right edge for pixels and hits. Require the [nested rule](../../crates/engine/examples/viewport-alloc/structural.rs)
to add the same allocation requests and bytes over the ordinary rule
at 8 and 8,192 siblings. Retain the [structural controls](#structural-selectors).

Compare every [guest reply](../../crates/isolator/tests/selector_lists.rs)
byte with native output, then check the title, all 160 pixels and
all 160 hit targets per mask independently. The three links are
3 px high. The blue top link is 10 px wide, the last link 12 px.
The middle spans 15 px for masks 0 and 1, 8 px for 2 and 3. The
middle and last links are red for 0 and 2, blue for 1 and 3. The
rest is white and has no link. Report both original paint observations
and any diagnostics separately without adjusting them.

## Structural selectors

Use the [48 local inputs](../../tests/compat/structural.md) with
Rust 1.88.0 on Linux. Keep the WPT and attribute observations separate.
Run the three test commands again with `--release` on the same guest.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
sha256sum -c tests/wpt/SHA256SUMS
sha256sum -c tests/fixtures/SHA256SUMS
nice -n 12 cargo test --offline --locked -p engine --lib css:: -- --nocapture
nice -n 12 cargo test --offline --locked -p engine --test structural --test attributes --test wpt --example viewport-alloc --no-fail-fast -- --nocapture
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
nice -n 12 cargo test --offline --locked -p isolator --features paint-checkpoint --test structural --lib --no-fail-fast -- --test-threads=1 --nocapture
nice -n 12 cargo clippy --offline --locked -p engine --lib --tests --example viewport-alloc -- -D warnings
nice -n 12 cargo clippy --offline --locked -p isolator --features paint-checkpoint --lib --test structural -- -D warnings
```

Check 15–17 tests per arm, 63–65 argument bytes, magnitudes 999,999
through 1,000,001, both list orders and 240 nested child steps.
Move the first link across parents. Expect widths 20, 30, 40 px to
become 40, 20, 30 in the new order. Check cancellation, repaint,
hit boundaries and the remaining only child after removal.

Compare [allocation requests](../../crates/engine/examples/viewport-alloc/structural.rs)
for two nonmatching rules with the same candidates. At fixed depth,
the extra calls and bytes for `li:only-child` over `li:root` must agree
for eight and 8,192 siblings. Check the reported computed style,
declaration and specified sizes against 232, 176 and 592 bytes on x86-64.

Require [guest and native frames](../../crates/isolator/tests/structural.rs)
to agree byte for byte, then check all pixels and hits. Each link is
four pixels high. The outer links are red under masks 0 and 2, blue
otherwise. The blue middle link spans 24 px under masks 0 and 1, 12 px
otherwise. A separate linked table under mask 3 must paint three
16 × 4 rows in red, blue, red order without hits. Record any fixed
paint observation failures separately and keep their constants unchanged.

## HTML attribute selectors

On Linux use Rust 1.88.0 and one Cargo job. From the root, check the
[local matrix](../../tests/compat/attributes.md) and the unchanged
[WPT selection](../../tests/wpt/README.md#combined-observations).
Repeat the test commands with `--release` and the same Wasm module.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
sha256sum -c tests/wpt/SHA256SUMS
sha256sum -c tests/fixtures/SHA256SUMS
nice -n 12 cargo test --offline --locked -p engine --lib css:: -- --nocapture
nice -n 12 cargo test --offline --locked -p engine --test attributes --test wpt --example viewport-alloc -- --nocapture
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
nice -n 12 cargo test --offline --locked -p isolator --features paint-checkpoint --test attributes --lib --no-fail-fast -- --test-threads=1 --nocapture
```

Check 511–513 body bytes and 15–17 tests per arm. Verify the earlier
declaration and the next rule on rejection. Require equal allocation
calls and bytes in style computation with one or 8,192 words before a
match. Check the 232-byte computed style and 176-byte declaration ceilings
on the 64-bit host. After editing both states, expect the navigation
width to fall from 70 to 20 px and the help rectangle to grow from
20 × 8 to 52 × 10 px. Confirm cancellation and a successful repaint.

Under masks 0–3, require [native and guest](../../crates/isolator/tests/attributes.rs)
reply equality. Expect one linked sheet, the badge image only with
both inline sources blocked, and blue link rectangles of 36 × 14,
18 × 14, 36 × 7 and 18 × 7 px respectively. Record any missed
[paint checkpoint](../decisions/071-paint-checkpoint.md) separately.
Diagnostic observations do not count as a pass.

## Styled document

The project-authored `color.html` and `color.css` use the three calibration
images above. Their checksums are in the same fixture manifest. Run
`cargo test --locked -p browser color_page` for the reference-width replay.
The Mac checks write `target/color.png` and verify a flat interior pixel in
the header after converting the display profile to sRGB. Expect 120×60 PNG, 90×60 JPEG, 64×48 enlarged GIF, a visible alternative
and no metadata or hidden marker. Never resolve the sheet as a document.

## TrueType fonts

Run `cargo test --locked -p engine --lib font::` for the isolated R4 font cases.
Check the [pinned assets](../decisions/014-fonts.md) with the fixture manifest.
At 16 px the AV pair advances 2694/128 px including kerning. Check UTF-8
clusters, composed accents, fallback, invalid ranges and resource limits.
Decode all 2,602 glyphs and check control bounds before comparing ink.
The pinned é reaches 1,424 design units above the baseline and e reaches 965.
The synthetic quadratic arch covers 10 of 16 samples in each of two pixels.
Check counters, fractional offsets, mask cancellation and independent work
limits. Repeat with `--release` before the test filter.

## Positioned RTL glyphs

Use Rust 1.88.0, a fresh absolute `CARGO_TARGET_DIR`, cached dependencies
and the wasm32-unknown-unknown target. Check the fixture manifest and
use the same release guest for both native checkpoint runs.

```sh
export CARGO_BUILD_JOBS=1 CARGO_INCREMENTAL=0
sha256sum -c tests/fixtures/SHA256SUMS
for profile in dev release; do
    nice -n 12 cargo test --locked --offline --profile "$profile" -p engine --test positioned_glyphs -- --test-threads=1
    nice -n 12 cargo test --locked --offline --profile "$profile" -p engine --lib -- font:: paint:: --test-threads=1
    nice -n 12 cargo clippy --locked --offline --profile "$profile" -p engine --lib --test positioned_glyphs -- -D warnings
done
nice -n 12 cargo rustc --locked --offline -p render-module --release --target wasm32-unknown-unknown -- -C link-arg=--max-memory=201326592
export BROWSER_RENDER_MODULE="$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/render_module.wasm"
for profile in dev release; do
    nice -n 12 cargo test --locked --offline --profile "$profile" -p isolator --lib --features paint-checkpoint checkpoint:: -- --test-threads=1 --nocapture
done
```

The [authored runs](../../crates/engine/tests/positioned_glyphs.rs)
exercise the Rust interface independently of any external shaper.
Compare every byte of bet, patah and alef in visual order against
separately placed glyph masks. At 32 px, the shifted patah alone
must cover 21 × 7 samples in a 6 × 3 mask. Verify overlap, signed
pen movement, the original AV pair and recovery after cancellation.
Check the [refusals](../../crates/engine/tests/positioned_glyphs/limits.rs)
for IDs, clusters, source and glyph counts, pen excursions, point
work and mask area. Record both [paint observations](../decisions/071-paint-checkpoint.md)
independently, including any failure and its diagnostic. No checkpoint
adjustment or claim of RTL page support.

## Pinned complex shaping

Run `sh tests/pinned-shaper/run.sh` from the repository root with pinned
Rust 1.88.0 and the reviewed local HarfBuzz. It honors `CARGO_TARGET_DIR`
and otherwise builds in `target`. The [adapter](../../tests/pinned-shaper/shape.py)
stops if the library or font digest differs. Never update a digest or an
expected position without a [fresh review](../decisions/229-pinned-shaper.md).

Each profile checks the face selected by the stylesheet, the literal
glyph records of four Hebrew runs and seven malformed packets per run.
Require exit status 2 with no output for each refusal. The final `cmp`
requires identical byte counts and mask digests in debug and release.
Compare the printed digests across hosts by hand. The script leaves the
engine build in place and removes its own temporary directory.

## Styled layout setup

Run `cargo test --offline --locked -p engine --lib styled::` in debug
and release. Check [one visit per computed value](../../crates/engine/src/styled/input/tests.rs)
under changing style masks and independent source-order roles. Require
the [mixed contexts](../../crates/engine/src/styled/tests/combined.rs)
to retain one picture lookup per layout, shared cell widths and baseline
alignment. Repeat the [embedded display checks](#offline-display-vectors)
including `--test space_trim`, [fixed paint observations](../decisions/071-paint-checkpoint.md)
and [paired setup and full layout controls](../../benchmarks/flow-cost.md#reproduction).
Keep the same font callback, masks, frame bytes and allocation requests.

## Inline storage

Run the [storage controls](../../crates/engine/src/styled/atomic/placement_tests.rs)
with Rust 1.88.0 in debug and release. Keep each 64-bit span within
88 bytes. Repeat the [allocation capture](../../benchmarks/viewport_alloc.py)
from clean checkouts on Linux, first at `666529f` and then at the
candidate. Compare all six cases after three warmups. Report the
range if the 100 samples differ. Retain the existing frame and link
checks even if allocation counts improve.

```sh
cargo test --offline --locked -p engine --lib styled::atomic::placement_tests
cargo test --offline --locked --release -p engine --lib styled::atomic::placement_tests
python3 -B benchmarks/viewport_alloc.py --capture >target/inline-alloc.txt
python3 -B benchmarks/viewport_alloc.py target/inline-alloc.txt
sh benchmarks/cascade.sh 666529f HEAD
```

## Scene storage

For [ADR 185](../decisions/185-scene-storage.md), run the [three-build
comparison](../../benchmarks/scene-storage.md#reproduction) from its own
revision. Keep the earlier nested study on its original checkout.
Check both fixture and WPT manifests. With locked cached Rust 1.88.0,
one job and incremental builds off, run from the repository root.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib -- styled:: layout:: paint:: --nocapture
cargo test --offline --locked -p engine --test mixed_contexts --test wpt -- --nocapture
cargo clippy --offline --locked -p engine --lib --tests -- -D warnings
cargo clippy --offline --locked -p isolator --features paint-checkpoint --lib \
    --test position --test floats --test mixed_contexts -- -D warnings
cargo test --offline --locked -p isolator --features paint-checkpoint --lib \
    --test position --test floats --test mixed_contexts --no-fail-fast -- --test-threads=1 --nocapture
```

Repeat the five host commands with `--release`. Require at most 136
bytes per scene on the pinned 64-bit hosts. Check [mixed clips and
hits](../../crates/engine/src/styled/tests/scene_storage.rs) at both
widths, cancellation, fresh replay and empty placement after absolute
layout. Check each style mask, discovery, both wires, refusal cases
and the [unchanged paint pauses](../decisions/071-paint-checkpoint.md).
Report any drift without changing the observations.

## Nested scene placement

For [ADR 181](../decisions/181-nested-cost.md), run these checks with
cached dependencies and Rust 1.88.0. Repeat the native and mixed guest
tests without `--release`. Both host profiles embed the same release
guest. Keep [both paint observations](../decisions/071-paint-checkpoint.md)
at the checked-in fuel positions, even on failure.

```sh
export CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
cargo test --offline --locked -p engine --release --lib -- styled:: paint::
cargo test --offline --locked -p engine --release --test mixed_contexts --test wpt
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p isolator --release --features cost-probe \
    --test mixed_contexts --test grid --test flex --test table --test run_in -- --test-threads=1 --nocapture
cargo test --offline --locked -p isolator --release --features paint-checkpoint --lib -- --test-threads=1 --nocapture
```

Check [buffer ownership and clip edges](../../crates/engine/src/styled/atomic/placement_tests.rs)
with and without translation. The [mixed tests](../../crates/engine/tests/mixed_contexts.rs)
also check text indices after prefixes, first-ID ownership when a
caption paints first, stretched hit gaps and one image lookup. Repeat
the [offline comparison](../../benchmarks/nested-cost.md#reproduction)
separately. A guest fuel stop has no bytes to compare.

## Joined text measurement

Run the [line tests](../../crates/engine/src/paint/line_tests.rs) with
`cargo test --locked --offline -p engine --lib -- font:: paint:: styled::`
and repeat with `--release`. Require identical advances against full
positioning across all twelve faces, mixed text, invalid sizes, scalar
boundaries, failed joins, cancellation and cold replay. Require the exact
stress-case work count. Then repeat the [two-build procedure](../../benchmarks/line-speed.md#reproduction)
and `python3 -B benchmarks/test_paint_work.py` for the retained reports.
For [ADR 173](../decisions/173-metrics-speed.md), check every scalar split
and same-length edits against shaping, including marks across a join.
Expect 16,436 ASCII metric visits on the scalar stress case. Run the
[post-165 comparison](../../benchmarks/metrics-speed.md#reproduction)
with the same callback on both builds and check all 20 allocation rows.

Run `cargo test --offline --locked -p protocol --test page_window` in
debug and release. Rebuild with `sh tests/build-renderer.sh`, export
`BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"` and run
`cargo test --offline --locked --release -p isolator --features embedded --test page -- --test-threads=1`.
Compare [nine text packets](../../benchmarks/metrics-speed.md#guest-correctness-controls)
on Linux, including the typed refusal above the scalar limit.
Recheck [partial paint](../decisions/071-paint-checkpoint.md) separately.

## Block edge costs

For [ADR 195](../decisions/195-row-cost.md) repeat the [pinned
comparison](../../benchmarks/row-cost.md#reproduction) first. Then use
one Linux job, Rust 1.88.0 and cached inputs under Bash at nice level 12.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1 RUST_TEST_THREADS=1
sha256sum -c tests/fixtures/SHA256SUMS
sha256sum -c tests/wpt/SHA256SUMS
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
for flag in '' --release; do
    cargo test --offline --locked $flag -p engine --lib -- css:: styled:: paint::
    cargo test --offline --locked $flag -p engine --test box_sizing --test page_patterns --test wpt --test mixed_contexts --test flow_replay --no-fail-fast -- --nocapture
    cargo clippy --offline --locked $flag -p engine --lib --tests -- -D warnings
    cargo test --offline --locked $flag -p isolator --features paint-checkpoint,cost-probe --test box_sizing --test page_patterns --lib --no-fail-fast -- --test-threads=1 --nocapture
done
rustfmt --edition 2024 --config skip_children=true --check crates/engine/src/{css/{lengths,box_sizing_tests},styled/boxes}.rs
python3 -B benchmarks/test_paint_work.py
python3 -B benchmarks/test_short_layout.py
sh tests/single-engine.sh
python3 tests/documentation.py
git diff --cached --check
```

Check auto against zero and percentage dimensions in both modes,
pixel edges with distinct signed sides, each fallback margin unit
and calculated padding before and after resize. Preserve the [sizing
and depth controls](#box-sizing), link hits and cancellation replay.
Compare all 22 allocation rows, 16 guest replies and per-request fuel
and memory. Record both original paint observations even on failure.
Leave the fixed positions and the guest budgets unchanged.

## Short line measurement

For [ADR 190](../decisions/190-short-layout.md) repeat the [paired
comparison](../../benchmarks/short-layout.md#reproduction), with the
same probe on both local trees. Check the Linux reports and both
profiles of the native line and page tests. Run from the project root
under Bash, Rust 1.88.0 and cached dependencies. Apply `nice -n 12`
to the shell for every build.

```sh
source ~/.cargo/env
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
for flag in '' --release; do
    cargo test --offline --locked $flag -p engine --lib -- font:: paint:: styled::
    cargo test --offline --locked $flag -p protocol --test page_window
    cargo clippy --offline --locked $flag -p engine --lib --tests -- -D warnings
done
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked --release -p isolator --features embedded --test page -- --test-threads=1
cargo build --offline --locked --release -p isolator --features embedded --bin isolated-renderer
cargo build --offline --locked --release -p protocol --lib
mkdir -p target/short
rustc --edition=2024 -O -D warnings benchmarks/page-reference.rs -L dependency=target/release/deps \
    --extern protocol=target/release/libprotocol.rlib -o target/short/reference
python3 -B benchmarks/metrics-guest.py target/release/isolated-renderer target/short/reference
for flag in '' --release; do
    cargo test --offline --locked $flag -p isolator --features paint-checkpoint --lib -- --test-threads=1 --nocapture
done
rustfmt --edition 2024 --check --config skip_children=true benchmarks/{line-speed,short-replay}.rs \
    crates/engine/src/{font/{ascii,metrics_tests,prefix,shape},paint/{line_tests,measurement}}.rs
python3 -B benchmarks/test_paint_work.py
python3 -B benchmarks/test_short_layout.py
sh tests/single-engine.sh
python3 tests/documentation.py
git diff --cached --check
```

Check that ineligible spans never initialize the saved key. Compare
late marks, controls and non-ASCII characters with full shaping at
the scalar limit, and verify joining after fallback on all twelve faces.
Keep the exact [stress counts](#joined-text-measurement), typed refusal
and both unchanged [paint observations](../decisions/071-paint-checkpoint.md)
separate from complete frame parity.

## M3 CPU compositing

With the [font implementation](../decisions/014-fonts.md) present, run
`shasum -a 256 -c tests/fixtures/SHA256SUMS`, then
`cargo test --locked -p engine --lib paint::` and
`cargo test --locked --release -p engine --lib paint::`.

The [replay suite](../../crates/engine/src/paint/replay_tests.rs) checks synthetic
styled content and the bundled reader. For R5, compare the scene and every
output byte with fresh layout and paint after viewport or content changes.
Check the expected border, padding and image colors independently. Other
paint cases exercise masks for all twelve faces, fractional clips, negative
bearings, scroll across zero, focus, alpha, cancellation and resource limits.
Before distribution, verify the [license](../../crates/engine/src/font/fixture/OFL.txt)
is present in the built bundle. These tests do not exercise presentation.

Run `python3 -B benchmarks/test_paint_work.py` to check the two
[Apple Silicon paint reports](../../benchmarks/paint-work.md#apple-silicon-replay)
and the [Linux viewport reports](../../benchmarks/paint-index.md)
on either host. Keep the Darwin byte counters separate from Linux KiB.
Repeat the [band and allocation checks](../../benchmarks/paint-index.md#reproduction)
with the same probes on both builds. Require every band to match the
corresponding rows of a full paint after reordering and changing clips.

For [retained paint](../../benchmarks/paint-work.md#reproduction), compare
the two serialized scenes and all three complete frames before timing.
Require offscreen invalid geometry and missing runs to fail, cancellation
at every item and both bands to retain ink from the adjacent line.
After changing replay, rebuild the [guest](renderer.md#import-free-build-experiment)
and verify the [partial paint checkpoint](../decisions/071-paint-checkpoint.md).

## Offline rendering baseline

For partial G4 and V03 evidence, run the [Linux baseline](../../benchmarks/README.md)
on a clean checkout. Run `cargo test --offline --locked -p engine --example offline -- --test-threads=1`
and repeat with `--release` before `--example`. Verify generated node counts,
the over-limit refusal, real frame and resize checks, corrupted reference
rejection, bounded controls and statistics. Use `sh benchmarks/run.sh` to
collect six sequential cases. Verify each process peak, the raw stage sums,
sample counts and summaries. Preserve the complete report. This does not
exercise the paired target builds above.

For M6, V03–V04 run the [viewport allocation controls](../../benchmarks/README.md#viewport-allocation-requests)
separately from timing. Check zeroing, growth, shrinkage, interval isolation,
overflow and replay rejection before capturing two clean Linux runs.
Require exact narrow scenes and top, scroll and resized pixels for every
cycle. Compare the first warm-up separately from the 100 steady samples.

For [block storage](../decisions/120-layout-storage.md), run the engine
library tests in debug and release with the styled filter below. Check
buffer capacities below, at and above eight slots. Require both the
pending ID and the painted ancestor to resume after nested blocks at
both widths. Compare each allocation row with the corresponding row
from the prior build. Require unchanged scroll and repaint requests
and no increase in layout calls or requested bytes. Compare scenes
and RGBA between builds as well as within each replay.

## Calculated style memory

For V03 and S03 follow the [paired Mac procedure](../../benchmarks/style-memory.md#reproduction)
on the two pinned revisions. Compare the separate probe's input and frame
bytes before accepting per-child peaks. Recompute paired differences from
the raw rows, excluding the three warm-up pairs in each case. Check
[scope and risks](../decisions/089-style-memory.md) before interpreting
these native results alongside signed worker measurements.

For [compact edges](../decisions/091-compact-edges.md), repeat the
[Linux comparison](../../benchmarks/compact-edges.md) separately. Require
matching HTML, both scenes and both frames before accepting memory results.
Run the calculation tests below for the 64-bit size ceiling and precision
after inheritance, removal from the map and cloning.

## HSL theme colors

For [ADR 193](../decisions/193-hsl.md), check the original fixture and
WPT hashes, then run from the project root on Linux. Repeat the tests
and Clippy with `--release` using the same release guest.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
sha256sum -c tests/fixtures/SHA256SUMS
sha256sum -c tests/wpt/SHA256SUMS
nice -n 12 cargo test --offline --locked -p engine --lib css:: -- --nocapture
nice -n 12 cargo test --offline --locked -p engine --test hsl --test modern_rgb --test wpt --example viewport-alloc --no-fail-fast -- --nocapture
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
nice -n 12 cargo test --offline --locked -p isolator --features paint-checkpoint,cost-probe --lib --test hsl --test modern_rgb --no-fail-fast -- --test-threads=1 --nocapture
nice -n 12 cargo clippy --offline --locked -p engine --lib --tests --example viewport-alloc -- -D warnings
nice -n 12 cargo clippy --offline --locked -p isolator --features paint-checkpoint,cost-probe --lib --test hsl --test modern_rgb -- -D warnings
```

Require all [48 HSL rows](../../tests/compat/hsl.md) separately from
the 592 pinned observations. Check [argument bytes](../../crates/engine/src/css/hsl_tests.rs)
at 1,023–1,025 and expanded components at 127–129. Only the excess
case should fail at each boundary. With 50% saturation and 25% lightness,
require red bytes 43, 43 and 42 at 109.999°, 110° and 110.001°
respectively. Check foreground inheritance,
transparent background and a reset border on invalid substitution.
Cancel painting and replay all 64 pixels and hits. Verify the 64-bit
computed, declaration and specified sizes against 232, 176 and 592
bytes. Compare the six release [allocation streams](#box-sizing)
before and after. Those stages exclude style computation.

For a separate CSS allocation comparison, parse one and 1,024 copies of
`<div style='color:hsl(210 50% 40%/50%)'></div>` with no separators.
Repeat with `rgb(51 102 153/50%)`. In a temporary Rust program using
the [same counter](../../crates/engine/examples/viewport-alloc/counter.rs),
wrap only `css::compute(&doc, &|_| None)` in `counter::measure`.
Require one #33669980 result per div. Compare calls and requested bytes
for both spellings at each count. Exclude markup construction, HTML
parsing and result checks from the interval.

For the [guest](../../crates/isolator/tests/hsl.rs), require complete
native reply equality and check every pixel and destination. On masks
0–3 the top 12 × 4 link should be #00ff7f, #000080, #807f7f and black.
Both links are [flow roots](../decisions/155-flow-root.md#margins-and-hits).
The transparent link below retains a separate destination on the cyan
or black backdrop. Compare transparent and opaque empty ordinary block
links with their hex equivalents. Only the opaque one produces a hit
in the absence of a border, padding or children. Check 252 and 253
nested divs plus html, body and the leaf against the shallow #336699
frame. Require document
refusal at 254 divs and recovery with a fresh shallow document.
Record fuel and memory for each request. Report missed [paint
checkpoints](../decisions/071-paint-checkpoint.md) separately without
moving the observations.

## Offline CSS color vectors

For R05, V02 and X1, follow the [corpus instructions](../../tests/wpt/README.md).
Check the hashes first and repeat the Cargo command with `--release` before
`--test`. Check the vector summary separately from Cargo's test count. Run
`cargo test --offline --locked -p engine --lib css::` for earlier regressions.

Report all selected rows, mismatches, unexpected passes and skips. Record any
crash or external timeout as an incomplete run. There is no per-row watchdog.
See [ADR 027](../decisions/027-offline-wpt.md), [ADR 125](../decisions/125-modern-rgb.md),
[ADR 146](../decisions/146-rgb-calc.md) and [ADR 154](../decisions/154-variable-color.md)
for the limits of this evidence. Require 142 matches, zero known failures,
zero unexpected results and no skips in [142 observations](../../tests/wpt/README.md#color-selection).
Verify 102 accepted positives and 40 invalid rejections. Check both
prior colors and the next width. Require the original root numbers
500 and −100 to give `#ff0000` and `#004080`. A separate copy with
31 and 47 must give `#1f0000` and `#2f4080`. Check [variables](../../crates/engine/src/css/variable_tests.rs)
below, at and above 32 names, 128 name bytes, 128 source and expanded
components, 34 nested lists and 1,024 bytes per text field. Verify
cycles through fallbacks and invalid computed values on links and borders.
Include the 1,023, 1,024 and 1,025 byte controls for both syntaxes.
Check [math](../../crates/engine/src/css/color_math_tests.rs) at 31,
32 and 33 operands and nesting levels. Cover signed zeros, nonfinite
arithmetic, unit rejection, rounding and signs below, at and above the
root font size. Use `-- --nocapture` with the CSS unit run for type sizes.

Run `cargo test --offline --locked -p engine --test modern_rgb` and repeat
with `--release` for R08. The [paint fixture](../../crates/engine/tests/modern_rgb.rs)
compares the scene and 6 × 4 frame against hex literals. Check all 16 blue
border pixels and eight interior pixels of half-opaque red on white.
Repeat with inherited channels and variable alpha. Then use calculated
foreground and border. Require opaque RGB
(167, 178, 204) inside and (51, 100, 128) on all four edges.
For the [guest check](../../crates/isolator/tests/modern_rgb.rs), run
`sh tests/build-renderer.sh` followed by
`BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm" cargo test --release --offline --locked -p isolator --features embedded --test modern_rgb --test page_style`.
Run both literal and calculated fixtures. At (10, 10) expect
half-opaque blue over white with masks 0 and 1,
half-opaque red over white with mask 2 and white with mask 3.
Require the same results when blue uses 32 nested signs and a later
green declaration uses 33. Repeat the blue check with the custom
property doubling chain and 32 substituted signs. Compare every native
and guest reply.
For the variable page require every pixel in the 32 × 32 frame to be
opaque magenta, blue, red and white respectively for masks 0–3.
Repeat [partial paint](renderer.md#disposable-renderer-launcher) on
the rebuilt guest with the existing pauses.

## Offline margin and padding vectors

For R05–R06, V01–V02 and X1, use the [same commands](../../tests/wpt/README.md#reproduction).
Require the separate box summary to match 72/72 in debug and release,
alongside the color results above. Check the [observation types](../../tests/wpt/README.md#margin-and-padding-selection)
against the pin. Nine computed calls use normal-flow geometry and 63 calls
use pre-layout styles. In the CSS unit run, require one parsed declaration
for each of 55 positive calls and none for each of 17 invalid calls.
Apply the same failure reporting rules as for color.

For [calculated edges](../decisions/085-calculated-edges.md), run the
[CSS tests](../../crates/engine/src/css/calc_tests.rs) with the CSS filter
above and the [geometry tests](../../crates/engine/src/styled/tests/calculations.rs)
with `cargo test --offline --locked -p engine --lib styled::`. Repeat both
with `--release`. Check spaces around operators, invalid units, atomic
fallback, inheritance and both sides of the 32-term and 1,024-byte limits.
Reuse one style map at 320 and 1024 px, checking the signed margin and the
padding crossing zero. Verify inline wrap and hit boundaries separately.

## Calculated dimensions

Run `cargo test --offline --locked -p engine --lib --test calculated_dimensions --test box_limits --test image_fitting`.
The [dimension checks](../../crates/engine/tests/calculated_dimensions.rs)
reuse a single style map across three widths, test a zero percentage
against an indefinite height and recheck children after stretch.
Keep the 592-byte specified and 232-byte computed style ceilings on
64-bit hosts. Verify the existing byte and term limits on both axes
and the original one-pixel sums as positive cases. With a rebuilt
guest, run the [image fitting checks](../../crates/isolator/tests/image_fitting.rs)
and compare image pixels and link boundaries across style masks and bands.

## Responsive size comparisons

Run `cargo test --offline --locked -p engine --lib --test responsive_sizes --test calculated_dimensions --test box_limits`.
The [responsive cases](../../crates/engine/tests/responsive_sizes.rs)
resize one map through the bounds, cross clamp limits, inherit a
percentage against a new basis and reflow a stretched grid child.
Check invalid fallback and both sides of the shared term and byte
ceilings. With the rebuilt guest, compare the [picture replies](../../crates/isolator/tests/image_fitting.rs)
with explicit dimensions under all four masks, including the clipped
band and the first point outside the link.

## Offline line height vectors

For R05–R06, V01–V02 and X1, run the [corpus checks](../../tests/wpt/README.md#reproduction)
in debug and release. Compare the [31 calls](../../tests/wpt/README.md#line-height-selection)
separately from the Cargo test count. Require 31 matches, zero skips
and zero failures. The CSS unit test must find 23
accepted declarations and eight invalid rejections. Apply the color
reporting rules and [review each changed result](../decisions/108-line-height.md#limits-and-review).

For [computed normal](../decisions/180-line-normal.md), require the
literal line 24 and its typed result with the original container rule.
In separate controls, override a 1.2 factor and 48 px length on a
non-keyword parent. Require 48 used pixels throughout. Run the
[typed cases](../../crates/engine/src/css/line_value_tests.rs) under the
CSS filter and the [geometry cases](../../crates/engine/src/styled/tests/calculations.rs)
under `styled::`. At 320 and 1024 px, check 24 px advances after a
change from 40 to 20 px for normal and a calculated factor, and 48 px
for the inherited percentage. With the linked baseline rule and all
four masks, verify the child inherits normal, normal, a 1.2 factor or
48 px while its used height remains 48 px. Compare masked frames with explicit
lengths and the complete native replies in [page_style](../../crates/isolator/tests/page_style.rs).
Use one rebuilt release guest and both host profiles.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --locked --offline -p isolator --features paint-checkpoint --lib --test page_style --no-fail-fast -- --test-threads=1 --nocapture
cargo test --release --locked --offline -p isolator --features paint-checkpoint --lib --test page_style --no-fail-fast -- --test-threads=1 --nocapture
```

Require both fixed [paint observations](../decisions/071-paint-checkpoint.md).
Report drift separately. A diagnostic pair cannot pass a failed test.

For [calculated line height](../decisions/110-line-calc.md), repeat the
CSS and styled tests above. Verify signed sums, overflow, invalid inputs,
both parser limits and pixel inheritance across changes of font size.
In the [resize test](../../crates/engine/src/styled/tests/calculations.rs),
check link bounds and line advance at 320 and 1024 px. Restyling the same
document must change the advance from 24 to 14 px.

For [container calculations](../decisions/115-line-sign.md), require
200, 2 and 5 px on computed lines 39–41. Run the [arithmetic cases](../../crates/engine/src/css/line_tests.rs)
with the same CSS filter. Check exact cancellation, invalid types,
the shared term and byte limits, nesting limits, unavailable widths
and number versus pixel inheritance. At both viewports, restyle the
container to 200, 300 and 400 px. Require 15, 20 and 25 px line heights
and the corresponding link bounds.

## Reader media widths

Run `cargo test --offline --locked -p browser --lib reader:: -- --test-threads=1`
in debug and with `--release` before the test filter. The [synthetic
cases](../../crates/browser/src/reader/width_tests.rs) use the trusted
color page identity. At 399.75 CSS px the home link ends at 25 px.
At 400 px the guide link takes its index and ends at 35 px. Require
cleared focus, a fresh click on the guide, one PNG shared by two
placements, its coral stripe at row 45 and fallback for a stylesheet
used as an image. Zoom back across the boundary and compare fresh
scenes. Change size or zoom between dispatch and commit, including a
stopped result and a max-width rule that hides the last link.

The [ordinary reflow control](../../crates/browser/src/reader/resources.rs)
checks stable style and pixel addresses, skipped hidden JPEG, changing
link geometry and retained focus. Keep the pinned color fixture checks
and ordinary plain page navigation in the same run.

## Relative blocks

Run the [sticky commands](#sticky-block-flow), adding
`--test relative_blocks --test basic_transforms --test margin_joining`
to the native engine tests. The [relative cases](../../crates/engine/tests/relative_blocks.rs)
pin offsets, resets, precedence, document extent, nested clips, link
indices, anchors and sibling positions. [Guest checks](../../crates/isolator/tests/sticky_flow.rs)
compare complete replies and check every pixel and hit under four policy
masks at three document offsets.

## Sticky block flow

For [ADR 214](../decisions/214-sticky-flow.md) use a cached Linux
toolchain with the wasm32 target. Run both profiles against one rebuilt
release module. Continue independent checks after any failure.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
sha256sum -c tests/wpt/SHA256SUMS
sha256sum -c tests/fixtures/SHA256SUMS
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
sha256sum "$BROWSER_RENDER_MODULE"
for flag in '' --release; do
    nice -n 12 cargo test --locked --offline $flag -p engine --lib -- css:: styled:: paint:: --nocapture --test-threads=1
    nice -n 12 cargo test --locked --offline $flag -p engine --test sticky_flow --test wpt --test mixed_contexts --test gradients --no-fail-fast -- --nocapture --test-threads=1
    nice -n 12 cargo test --locked --offline $flag -p isolator --features paint-checkpoint --lib --test sticky_flow --test position --no-fail-fast -- --nocapture --test-threads=1
    nice -n 12 cargo clippy --locked --offline $flag -p engine --lib --test sticky_flow --test wpt --test mixed_contexts --test gradients -- -D warnings
    nice -n 12 cargo clippy --locked --offline $flag -p isolator --features paint-checkpoint --lib --test sticky_flow --test position -- -D warnings
done
```

Require all [32 sticky inputs](../../tests/compat/sticky_flow.md)
and separately all [592 pinned observations](../../tests/wpt/README.md#combined-observations).
Check 232, 176 and 592 byte ceilings for computed style, declaration
and specified style. The scrolled native frame must match the expected
ink and links, including pinned focus and release at the content bottom.
Compare v4 bytes and hit destinations under all four masks. Preserve
the [fixed paint observations](../decisions/071-paint-checkpoint.md)
and record their diagnostics separately from compatibility results.

## Absolute insets

Run `cargo test --locked --offline -p engine --test absolute_insets --test relative_blocks --test sticky_flow`.
The [native cases](../../crates/engine/tests/absolute_insets.rs) pin
opposite edges, percentages, stretching, nested owners, limits, clipping,
overlap, automatic margins, anchor positions and fixed scroll behavior.
Repeat the [positioned checks](#automatic-positioned-boxes) with the
rebuilt guest. The [badge case](../../crates/isolator/tests/position.rs)
requires full reply equality, exact pixels and matching link hits under
all four style masks at three offsets.

## Relative items

Run `cargo test --offline --locked -p engine --test relative_items --test flex_layout --test grid_tracks --test item_order`.
The [card cases](../../crates/engine/tests/relative_items.rs) exercise
stretched and reversed placements, unchanged sibling slots, moved text
and fragment targets, implicit and spanning grid areas, clipped links
and the viewport basis of fixed links. Repeat the
[position checks](#automatic-positioned-boxes) with a rebuilt module.
The [guest test](../../crates/isolator/tests/position.rs) compares full
replies under all four style masks, including the last visible column,
first clipped column and the same badge in a later band.

## Automatic positioned boxes

Run `cargo test --offline --locked -p browser --lib reader::` with
and without `--release`. The [fixed link checks](../../crates/browser/src/reader/fixed_tests.rs)
cover a 2× zoomed native viewport at 100 CSS px scroll. At (39, 39)
activate the fixed link. At either 40-point edge activate the ordinary
link beneath it. Tab focus on the fixed link preserves scroll. Moving
to the offscreen document link still scrolls to reveal it.

For [ADR 182](../decisions/182-position-flow.md) use Linux with
Rust 1.88.0, one Cargo job and the cached locked dependencies. Run
both host profiles on the same rebuilt release module.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib -- css:: styled:: paint:: --nocapture
cargo test --offline --locked -p engine --test mixed_contexts --test wpt -- --nocapture
cargo test --offline --locked -p isolator --features paint-checkpoint --test position -- --test-threads=1
cargo test --offline --locked -p isolator --features paint-checkpoint --lib -- --test-threads=1 --nocapture
```

Repeat each Cargo command with `--release`. Check both checksum lists.
Keep all [592 calls and rows](../../tests/wpt/README.md#combined-observations)
in scope. Verify the [cascade](../../crates/engine/src/css/position_tests.rs),
including inheritance, rollback, invalid values and suppression.
Require 232-byte computed and 176-byte declaration ceilings. Check the
[static positions and hits](../../crates/engine/src/styled/tests/position.rs)
at fractional scroll and double scale, with the same clips on paint
and reverse hits. Require cancellation and fresh replay. Compare
updates through absolute, fixed, static and cleared styles against
fresh layouts and every RGBA byte at 100 and 60 px. Check the
[context cases](../../crates/engine/src/styled/tests/position_contexts.rs)
for shifted inline positions, independent sizes, source ownership,
one image lookup and unchanged sibling flow.

Compare [native and guest](../../crates/isolator/tests/position.rs)
bytes before checking pixels and hit edges. Expect image discovery
and respective content heights of 40, 40, 40 and 56 px under masks
0–3. Require document slices to agree from row 12, and v2 and v4
to agree on overlapping boxes. Exercise depths 253–255 under the
implied root and body and runs of 4,095–4,097 scalars. Check both
[fixed pauses](../decisions/071-paint-checkpoint.md) independently.
Report drift without adjusting either offset. Compare the [six
allocation workloads](../../benchmarks/README.md#viewport-allocation-requests)
and [twelve scene and frame streams](../../benchmarks/compact-edges.md#reproduction)
with `4acc212`, using only the comparison stage of the latter.

## Horizontal text alignment

For [ADR 189](../decisions/189-text-align.md), use the cached Rust
1.88.0 toolchain, one Cargo job and incremental builds off. Rebuild
the release guest once, then repeat each host command with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib -- css:: styled:: --nocapture
cargo test --offline --locked -p engine --test text_align --test mixed_contexts --test wpt -- --nocapture
cargo test --offline --locked -p engine --example viewport-alloc -- --test-threads=1
cargo clippy --offline --locked -p engine --lib --tests -- -D warnings
cargo clippy --offline --locked -p isolator --features paint-checkpoint --lib --test text_align -- -D warnings
cargo test --offline --locked -p isolator --features paint-checkpoint --lib --test text_align --no-fail-fast -- --test-threads=1 --nocapture
```

Check all [24 authored fragments](../../tests/compat/text_align.md)
and separately all [592 pinned calls](../../tests/wpt/README.md#combined-observations).
Require the computed keyword across inheritance and cascade resets,
all 15 alignment and line-height pairs, a usable link on each wrapped
fragment, cancellation and exact fresh pixels on recovery. Check the
232-byte computed, 176-byte declaration and 712-byte suspended flow
ceilings on the pinned 64-bit host. Verify viewport allocation controls.

Under masks 0–3 expect the two image slots to start at (80, 40),
(80, 0), (40, 40) and (0, 0) px respectively. Compare native and
interpreted replies including the offset band and full-run limit
at 4,095, 4,096 and 4,097 scalars. Report both original paint
observations separately from the mask and limit checks.

## Horizontal floats

For [ADR 183](../decisions/183-float-flow.md), run the following on
Linux in both profiles, adding `--release` to the host tests for the
second run. Use the same release guest and both fixed paint observations.

```sh
sha256sum -c crates/script/fixtures/SHA256SUMS
cargo test --offline --locked -p engine --lib -- css:: styled:: paint::
cargo test --offline --locked -p engine --test mixed_contexts --test wpt -- --nocapture
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p isolator --features paint-checkpoint --test floats --lib --no-fail-fast -- --test-threads=1 --nocapture
```

Require [cascade and recovery](../../crates/engine/src/css/float_tests.rs),
the original storage ceilings, [line positions and links](../../crates/engine/src/styled/tests/floats.rs)
and [scene and pixel replay](../../crates/engine/src/styled/tests/floats/replay.rs)
at 320 and 1024 px. Compare the inert tile fixture separately from
the worker. The [guest tests](../../crates/isolator/tests/floats.rs)
compare native bytes on both wires, scrolled hits, four masks and
discovery, depth 253–255 and run lengths 4,095–4,097. Review any
[paint drift](../decisions/071-paint-checkpoint.md) independently.
Compare the [12 scene and pixel streams](../../benchmarks/compact-edges.md#reproduction)
and [six allocation cases](../../benchmarks/README.md#viewport-allocation-requests)
to `4acc212`. Keep the same compiler and callbacks on both builds.

## Logical sizes and insets

Run `cargo test --locked --offline -p engine --lib --test logical_sizing --test logical_edges --test variable_edges --test relative_items`.
The [size and position cases](../../crates/engine/tests/logical_sizing.rs)
check final link rectangles, limits, competing priorities, inherited
offsets, invalid lists and variable substitution. The formerly
unsupported `max-inline-size:10px` now has a positive computed limit
check alongside malformed and unknown variants. Run the isolated
[logical edges](#logical-edges) checks below. The additional
[guest case](../../crates/isolator/tests/logical_edges.rs) compares
every pixel and link hit under all four combinations of blocked styles.
Keep the 48 original margin and padding cases separate.

## Logical edges

For [ADR 199](../decisions/199-logical-edges.md), build one release
guest. On Linux repeat the host tests and Clippy with `--release`.
Keep the existing paint observations even when a fixed pause fails.

```sh
export RUSTUP_TOOLCHAIN=1.88.0 CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=1
sha256sum -c tests/fixtures/SHA256SUMS
sha256sum -c tests/wpt/SHA256SUMS
nice -n 12 sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
nice -n 12 cargo test --offline --locked -p engine --lib -- css:: styled:: paint:: --nocapture
nice -n 12 cargo test --offline --locked -p engine --test logical_edges --test box_sizing --test wpt --example viewport-alloc --no-fail-fast -- --test-threads=1 --nocapture
nice -n 12 cargo test --offline --locked -p isolator --features paint-checkpoint --lib --test logical_edges --no-fail-fast -- --test-threads=1 --nocapture
nice -n 12 cargo clippy --offline --locked -p engine --lib --test logical_edges --test box_sizing --test wpt --example viewport-alloc -- -D warnings
nice -n 12 cargo clippy --offline --locked -p isolator --features paint-checkpoint --lib --test logical_edges -- -D warnings
```

Count the [48 local inputs](../../tests/compat/logical_edges.md) and
592 pinned observations independently. Check both sides of the
32-term and 1,024-byte calculation limits, resize after cancellation,
the computed units and the eight guest frames separately. Record both
[paint diagnostics](../decisions/071-paint-checkpoint.md) on failure.
Check computed, declaration and specified sizes against 232, 176 and
592 bytes. Compare ordinary sibling requests and the six [allocation
streams](#box-sizing) with the unchanged base.

## Box sizing

For [ADR 188](../decisions/188-box-sizing.md), use Rust 1.88.0 and one
Cargo job on Linux. Check the original rendering and WPT files. Rebuild
one release guest, then repeat the host tests and Clippy with `--release`.

```sh
sha256sum -c tests/fixtures/SHA256SUMS
sha256sum -c tests/wpt/SHA256SUMS
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib -- css:: styled:: paint:: --nocapture
cargo test --offline --locked -p engine --test box_sizing --test wpt --test mixed_contexts --test flow_replay --no-fail-fast -- --nocapture
cargo test --offline --locked -p isolator --features paint-checkpoint,cost-probe --test box_sizing --lib --no-fail-fast -- --test-threads=1 --nocapture
cargo clippy --offline --locked -p engine --lib --tests -- -D warnings
cargo clippy --offline --locked -p isolator --features paint-checkpoint,cost-probe --lib --test box_sizing -- -D warnings
```

Require all [24 local rectangles](../../tests/compat/box_sizing.md) and
[592 pinned observations](../../tests/wpt/README.md#combined-observations)
separately. Check malformed recovery, the two storage ceilings, query
widths and axis tags. Check [image content and resized pixels](../../crates/engine/tests/box_sizing/replay.rs)
after cancellation. The [v4 checks](../../crates/isolator/tests/box_sizing.rs)
compare complete guest and native replies. In mask order 0–3 the first
link has height 20, 0, 20, 0 and the second has width 40, 40, 70, 0.
Expect success through element depth 256, document refusal at 257 and
recovery on a new request. Record both [fixed paint checks](../decisions/071-paint-checkpoint.md)
independently. Diagnostic offsets never count as successful checks.

For allocation controls build `cargo build --offline --locked --release -p engine --example viewport-alloc`
before and after the change. Run each binary once per argument in the
order `index guide color 1000 10000 100000`. Compare the complete stdout
streams with `cmp`, including the three warm-ups and 100 measured cycles
for each [workload](../../benchmarks/README.md#viewport-allocation-requests).
These counts cover retained scroll, reflow and repaint only.

## Responsive box limits

Run the [box limit checks](#box-limits) with the rebuilt guest.
The [additional native comparisons](../../crates/engine/tests/box_limits.rs)
check eight complete scenes separately from the original 72 cases.
The [cascade checks](../../crates/engine/src/css/limits_tests.rs)
cover a missing query basis, inherited fonts, substitution and
conflicting limits. The [guest checks](../../crates/isolator/tests/box_limits.rs)
compare whole replies and check the centered column and clickable
boundary at three widths under all four style masks.

## Box limits

For [ADR 230](../decisions/230-box-limits.md), rebuild the guest and run
the native checks in both profiles.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib --test box_limits -- --nocapture
cargo test --offline --locked --release -p engine --lib --test box_limits -- --nocapture
cargo test --offline --locked --release -p isolator --features embedded --test box_limits -- --test-threads=1
```

Require all [72 local cases](../../tests/compat/box_limits.md). Check the
[generated flex rows](../../crates/engine/tests/box_limits/controls.rs)
against repeated freezing and fluid images in six measured containers.
Absent limits must produce the identical scene. The
[guest checks](../../crates/isolator/tests/box_limits.rs) cover every
pixel and hit under four masks and three widths, four layout modes, and
refusal past the depth limit with recovery.

## Nested float replay

For [ADR 186](../decisions/186-flow-replay.md), use one Linux Cargo job,
Rust 1.88.0 and the same release module in both host profiles. Verify
`tests/fixtures/SHA256SUMS` and `tests/wpt/SHA256SUMS` with
`sha256sum -c` from the root. Repeat both Cargo commands with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --test flow_replay --test wpt -- --nocapture
cargo test --offline --locked -p isolator --features paint-checkpoint --test position --test floats --lib -- --test-threads=1 --nocapture
```

Require the inline point at (94, 12) and (30, 24) at 1× and 2×.
Compare fresh scenes and pixels after edits and cancelled paint. Keep
the [592 observations](../../tests/wpt/README.md#combined-observations)
separate. Require matching native and guest replies, including the
last allowed document row and a layout refusal one row beyond.
In mask order 0–3 expect image left edges 13, 13, 57 and 57 px and
document heights 26, 29, 26 and 29 px. Compare rows 20–51 and their
destinations against the original painting.

## Offline display vectors

For R05–R06, V01–V02 and X1, run the [corpus checks](../../tests/wpt/README.md#reproduction)
in both build modes. Check the separate [display summary](../../tests/wpt/README.md#display-selection)
for 275 calls, 275 matches, zero skips and zero failures. Require
exactly 216 parsed positive declarations and 55 invalid rejections
in the CSS unit test. Exercise the four remaining caller groups
through the [shared mutation sequence](../../crates/engine/tests/wpt/affected.rs).
Check the [mixed style masks](../../crates/isolator/tests/mixed_contexts.rs)
for a fixed element with a competing float. Both style sources enabled
must place the link on the left. Blocking only the attribute moves
the link to the right. Blocking the sheet removes the hit surface.
Review the prior display values and following width for every literal
as [ADR 116](../decisions/116-display-vectors.md) describes. Apply the
color reporting rules for crashes and timeouts.

For [normal flow aliases](../decisions/118-display-flow.md), verify escapes,
comment boundaries, invalid combinations, importance and hidden content
with the CSS tests. Run `cargo test --offline --locked -p engine --lib styled::tests::display_flow`
and repeat with `--release`. The [local link fixture](../../crates/engine/src/styled/tests/display_flow.rs)
checks a 20 px inline box and 170 and 522 px block boxes at viewport widths
of 320 and 1024 px. Check both sides of the hit boundary and a red padding
pixel. Require equal scenes and byte-identical 1× frames for every alias.

Run `cargo test --offline --locked -p engine --test mixed_contexts`.
The [mixed checks](../../crates/engine/tests/mixed_contexts.rs) place
an implicit grid inside a flex row and a flex row inside a grid. Check
wrapping, source link order, reordered captions and one image lookup
through 32 nested flex, grid and table groups. Repeat in release.

For [implicit grids](../decisions/177-grid-flow.md), run
`cargo test --offline --locked -p engine --lib -- grid` in both profiles.
Check [row geometry](../../crates/engine/src/styled/tests/grid.rs),
including the 34 px minimum in 25 px, anonymous text through boxless
links, empty boxes and separate margins. Verify all eight forms against
[explicit stacked boxes](../../crates/engine/src/styled/tests/grid/replay.rs)
at 320 and 1024 px, including cancellation and exact recovery. Count
one image lookup through 40 mixed tables and grids. Keep computed
and declaration sizes at 232 and 176 bytes on x86-64.

For [single-line flex](../decisions/176-flex-flow.md), run
`cargo test --offline --locked -p engine --lib -- ::flex::` in both
profiles. Check [anonymous text, overlap and shrink floors](../../crates/engine/src/styled/tests/flex.rs),
including 253–255 nested containers and exactly two measurements of
the innermost word for each accepted depth. Check 2,048 measurements
for 1,024 items in one row. [Replay all eight forms](../../crates/engine/src/styled/tests/flex/replay.rs)
at 320 and 1024 px. Check the first baseline, cancellation, exact
scene and frame equality within each outer role, run-in destination,
table sizing and a single image lookup per layout.

For [block tables](../decisions/172-table-flow.md), run
`cargo test --offline --locked -p engine --lib -- ::table::` in both
profiles. The [fixtures](../../crates/engine/src/styled/tests/table.rs)
use 10 px advances. Require a second column at 20, 35 and 50 px
as space grows. Compare full scenes and frames for repaired and
explicit grids at 320 and 1024 px. Check cancellation and recovery,
source links after group ordering, cell edges, image reflow and
both sides of a nested block. Keep HTML display defaults unchanged.

The same filter includes [additional table roles](../../crates/engine/src/styled/tests/table/roles.rs).
Require the group to put the second track at 50 px and the third
at 80 px. Check column, group, row and cell colors on both sides of
the boundary. Verify the 34 px caption minimum, a border outside the
caption content, inline repair, a first row baseline with a multiline
cell, and no image or link from ignored descendants. Compare
[replay](../../crates/engine/src/styled/tests/table/roles/replay.rs)
for all five inline and run-in spellings at 320 and 1024 px. Include
the image and implied ancestors at depths 255, 256 and 257. For a
single inline table between ordinary text, require one outer text
measurement and three for a single cell word (two probes and placement).

For [horizontal ruby](../decisions/174-ruby-flow.md), run
`cargo test --offline --locked -p engine --lib -- ruby` in both profiles.
Check [column geometry](../../crates/engine/src/styled/tests/ruby.rs)
at 73 and 74 px, source links, duplicate annotations, anchors, block and
run-in placement. Require all three inline spellings to match every pixel
of independently stacked lines at 320 and 1024 px after cancellation.
Check [line and resource boundaries](../../crates/engine/src/styled/tests/ruby/boundaries.rs)
separately. Run `sh tests/build-renderer.sh` and
`BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm" cargo test --offline --locked --release -p isolator --features embedded --test ruby -- --test-threads=1`.
Require [native and guest](../../crates/isolator/tests/ruby.rs) agreement
under all four v4 masks and on both sides of the 4,096-scalar ceiling.
Compare v2 and v4 pixels, hit rows and a band starting at row 16.
In the mixed grid test at 40 and 320 px, verify one annotation advance,
row height and links even after moving the run-in to its receiver.
Require exact v4 agreement at 255 and 256 levels and a document
refusal at 257 even for transparent inline descendants.

For [run-in flow](../decisions/166-run-in.md), run
`cargo test --offline --locked -p engine --lib -- run_in` in both profiles.
Compare [all 11 spellings](../../crates/engine/src/styled/tests/run_in/boundaries.rs)
against equivalent authored inlines at 320 and 1024 px, including entire
scenes, RGBA and cancellation. Check the nested 25 px anchor, source link
order, hidden and boxless siblings, anonymous groups, image arrival at
200 levels and source numbering even when the receiving marker paints
first. Keep the 22 parser and computed results separate from geometry.

Run `cargo test --offline --locked -p engine --lib styled::tests::combined`
in both profiles. Check grid tracks against the atomic minimum and
preferred widths, a single image lookup through 40 alternating contexts,
and the half-leading of a ruby base beside a multiline inline block.
In the [guest test](../../crates/isolator/tests/table.rs) compare one
and 40 alternating levels under each mask. Check every pixel and hit
against the single-level fixture and the native renderer.

For [atomic flow roots](../decisions/171-atomic-flow.md), run
`cargo test --offline --locked -p engine --lib -- atomic run_in`
and repeat with `--release`. Check [native geometry](../../crates/engine/src/styled/tests/atomic.rs)
at 59 and 70 px, indentation at 51 and 52 px, bottom margin fallback,
ordinal and ID ownership, image arrival, percentage height and overflow hits.
In [style tests](../../crates/engine/src/css/list_tests.rs), reject a
source-width query for a moving prefix but accept definite inner widths. [Replay](../../crates/engine/src/styled/tests/atomic/replay.rs)
all 17 spellings at 320 and 1024 px. Require complete scene and RGBA
agreement with the explicitly placed reference, cancellation and
recovery. Exercise 253–255 nested elements and 4,095–4,097 scalars.
Keep the two over-limit refusals separate from accepted layouts.
Repeat the [scene comparison](../../benchmarks/compact-edges.md#reproduction)
and all six [allocation cases](../../benchmarks/README.md#allocation-results-at-55a7df0).

For [block flow roots](../decisions/155-flow-root.md), run
`cargo test --offline --locked -p engine --lib -- flow_root` in both
profiles. Check the [computed modes](../../crates/engine/src/css/list_tests.rs),
including inheritance, root, replaced elements and hidden content.
The [layout tests](../../crates/engine/src/styled/tests/flow_root.rs)
check both edges of a 37 px transparent linked box at 320 and 1024 px.
Require the next block at 11 px after an empty ordinary block and at
20 px after an empty flow root. Verify signed gaps, marker numbering,
image arrival, cancellation and complete RGBA equality within each
group of spellings.

For [inline flow list items](../decisions/164-inline-list.md), run
`cargo test --offline --locked -p engine --lib -- inline_list list_tests`
in both profiles. Check [inside markers](../../crates/engine/src/styled/tests/inline_list.rs)
in mixed lists, at 92 and 93 px, with empty links, trim rules, tall
descendants, forced breaks and replacement images. Compare all eight
spellings at 320 and 1024 px. Require focus to change only the owning
run and cancelled replay to recover. The [guest controls](../../crates/isolator/tests/inline_list.rs)
compare image discovery and v4 frames under each mask with native replies.
Require literal blue 2, blue 1, red 2 and absent labels in mask order,
including their punctuation and trailing space. Check the same wrapped
link on v2 and v4. For mixed run-ins and inline list items, verify
source ordinals, visible marker spans and inherited hard breaks in
[the boundary regressions](../../crates/engine/src/styled/tests/run_in/boundaries.rs).

For [block flow list items](../decisions/145-list-flow.md), run
`cargo test --offline --locked -p engine --lib -- list_flow list_tests`
in both profiles. Check [inheritance and declaration rejection](../../crates/engine/src/css/list_tests.rs)
and [outside placement](../../crates/engine/src/styled/tests/list_flow.rs).
At 320 and 1024 px require identical scenes and complete frames for all
11 spellings, a painted gutter, exact marker and link edges and unchanged
second-line indentation. Check empty, tall and fixed-height content,
image replacement, counter resets, signed limits and cancellation.
In the embedded `page_style` command below, compare each list reply
with native rendering. Only the mask blocking attributes while allowing
style elements should expose the linked red decimal marker. The content
link survives every mask.

The separate [calculated marker test](../../crates/isolator/tests/page_style.rs)
uses a 15 px threshold inside `sign()`. With both style sources allowed,
expect a blue decimal marker from the 14 px attribute. With only the
sheet allowed, expect red from its 16 px rule. With the sheet blocked,
expect no marker or marker hit. Compare every guest reply against both
the native renderer and a literal-color control.

For [contents](../decisions/137-display-contents.md), run
`cargo test --offline --locked -p engine --lib --test wpt -- display`
in both profiles. The [computed checks](../../crates/engine/src/css/display_tests.rs)
cover invalid combinations, explicit inheritance, root and exceptional
tags, child selectors and percentage bases. The [layout cases](../../crates/engine/src/styled/tests/display_contents.rs)
compare full scenes, link edges, descendant anchors, 160 and 512 px
child backgrounds and all 1× frame bytes at 320 and 1024 px. Require
no anchor coordinate or paint for the wrapper, preserved outer fragments
and adjacent margins, wrapping after image fallback and cancellation.

Rebuild with `sh tests/module.sh` and `sh tests/build-renderer.sh`.
Set `export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"` and run
`cargo test --offline --locked --release -p isolator --features embedded --test page_style --test flow_root --test inline_list --test run_in --test table --test ruby --test grid --test flex --test mixed_contexts -- --test-threads=1`.
The serial `sh tests/isolated.sh` suite includes the flow-root, inline-list, run-in,
table, grid, flex and space-trim tests on the same release guest as the RGB checks.
For [mixed contexts](../../crates/isolator/tests/mixed_contexts.rs), compare
the complete guest reply with native output. Require the pixels and
the destination at every position to match ordinary lines at offsets
0 and 20 under all four masks. Check nested grids inside flex items.
For [implicit grids](../../crates/isolator/tests/grid.rs), check native
and guest equality for scans and frames with all four style masks.
Under the sheet the empty link extends from (8, 48) through (87, 71).
Check both wires and a 20 px band for the moved run-in. Require document
rejection at depth 257 and layout rejection at 4,097 scalars, including
the two preceding accepted sizes in each case. Repeat with
`--features cost-probe` and `--nocapture` for fuel and linear memory.

For [flex](../../crates/isolator/tests/flex.rs), repeat `--test flex`
in both profiles. Require complete native and guest byte agreement
for image discovery and rendering under every v4 mask. The second
link starts at x = 68, 28, 48 and 28 in mask order. Compare v2 and v4
pixels and hits with both style sources present. Require identical
frames at one, 253 and 254 nested containers and document refusal
at 255. Exercise 4,095–4,097 scalars and require a layout refusal only
on the last case. Repeat with `--features cost-probe` and `--nocapture` to record
fuel, linear memory and exhaustion separately from geometry.
For [tables](../../crates/isolator/tests/table.rs), require byte equality
between each native and guest scan and frame. With the sheet active
the link ends at x = 88 and y = 38. Check blue and red with and
without the attribute, and a white control with the sheet blocked.
The hidden image must never enter discovery. Compare one and 200
nested grids as entire replies. In [table wrapper cases](../../crates/isolator/tests/table/roles.rs),
compare the caption image, source scans, column color and the link
edge after movement under all masks. Verify one and 253 inline tables
agree in height, pixels and hit edges. On v2 and v4, verify the same
wrapped table pixels and link from (0, 20) through (47, 45). Use `--features cost-probe` and
`--nocapture` to record fuel and linear memory per reply.

Repeat in debug. The [atomic cases](../../crates/isolator/tests/run_in/atomic.rs)
under `run_in` require byte-identical native and guest image discovery
and frames, a decoded image under every mask, a label in the receiving
block under mask 2 and a 44 px auto box wrapping intact on v2 and v4.
For [run-in](../../crates/isolator/tests/run_in.rs), require full native
and guest reply equality, heights of 46, 36, 46 and 55 px in mask order,
and linked blue, blue, red and white leading pixels. Only the third mask
exposes the decimal marker. Repeat with `--features cost-probe` and
`--nocapture` to read guest fuel and linear memory per mask.
In the [flow root case](../../crates/isolator/tests/flow_root.rs), require
native and guest bytes to agree for every image scan and page. Only
`visible` may be discovered. At (75, 16) require red, red, blue and
white in mask order. When the sheet applies, check both sides of the
24 px box's bottom edge and the effect of the attribute on the marker.
Require the [guest](../../crates/isolator/tests/page_style.rs) to discover
the child image for all four masks. The image with a sheet rule and
the one with an attribute return only when that source is blocked.
Require linked widths of 20, 30, 25 and 35 px in mask order on white.
Repeat the [partial paint checks](renderer.md#disposable-renderer-launcher)
on the rebuilt guest before integration.

## Offline white-space vectors

For R05–R06, V01–V02 and X1, run the [corpus checks](../../tests/wpt/README.md#reproduction)
in debug and release. Verify the [72 calls](../../tests/wpt/README.md#white-space-selection)
separately from the Cargo test count. Require 54 accepted declarations
and 18 invalid rejections. Check for 72 matches, no failures and no
skips. Require each invalid input to retain `normal`, `pre`, `nowrap`,
`pre-line`, `pre-wrap`, `break-spaces`, `preserve-breaks nowrap` and
`preserve nowrap discard-before discard-after discard-inner` in separate documents. Verify the following
width in each. Review every changed result under [ADR 122](../decisions/122-white-space-vectors.md)
and apply the color reporting rules for crashes and timeouts.

The [combined count](../../tests/wpt/README.md#combined-observations) must
give 592 matches, zero failures and zero skips across 592 observations.
Count the declaration and computed checks together for each input call.

For the [alias checks](../decisions/123-space-flow.md), run
`cargo test --offline --locked -p engine --lib white_space_aliases`.
At 70 and 320 px require the same scene and every RGBA byte as the
corresponding canonical keyword. Check the narrow soft break and the
preserved newline in the wide layout. For [nowrap](../decisions/124-nowrap.md)
also run `cargo test --offline --locked -p engine --lib nowrap` in both
profiles. Verify collapse across hidden children, mixed wrap opportunities,
forced breaks, image and fallback positions, linked padding, overflow
and run limits. Compare the [scene and frame streams](../../benchmarks/compact-edges.md#reproduction)
against `ae8c64b` using only the twelve calls to `compare` for parity.

For [pre-line](../decisions/130-text-breaks.md), run
`cargo test --offline --locked -p engine --lib pre_line` in both profiles.
The [fixtures](../../crates/engine/src/styled/tests/pre_line.rs) require
a 50 px exact fit and 49 px soft wrap with fixed advances, normalized CR,
CRLF and LF, consecutive and terminal breaks, nested padding, link hits
and mixed modes. With pinned fonts, compare all four spellings with
`AB CD<br><br>EF GH` under normal flow. Require equal scenes and full
RGBA frames at 32 and 320 px. Verify 10,000 breaks between two runs,
paint at 4,095 and 4,096 scalars, refusal at 4,097 and cancellation.
Run `sh tests/module.sh` and repeat the [partial paint check](../decisions/071-paint-checkpoint.md)
on the rebuilt module. Compare [allocation requests](../../benchmarks/README.md#block-layout-storage)
on the six retained workloads against `1f9d279`.

For [pre-wrap](../decisions/147-preserve-wrap.md), run
`cargo test --offline --locked -p engine --lib pre_wrap` in both profiles.
The [geometry cases](../../crates/engine/src/styled/tests/pre_wrap.rs)
use 10 px advances to check a 40 px exact fit and a 39 px wrap,
nested edges, overflow hits, mixed modes, normalized breaks, image
boundaries, alt width and default tab stops. The [replay checks](../../crates/engine/src/styled/tests/pre_wrap/replay.rs)
compare the four spellings against explicit preformatted breaks at
40 and 320 px, including every scene entry and RGBA byte. Check tab
pixels against eight spaces, a 10,000-space sequence with a measurement
counter, cancellation, and 4,095 through 4,097 scalars for text and tabs.
Repeat the guest smoke and fixed paint checks above. Compare the six
allocation workloads and twelve scene and frame streams against `f03f752`.

For [box trimming](../decisions/156-space-trim.md), run
`cargo test --offline --locked -p engine --lib space_trim` in both profiles.
Compare [edge cases](../../crates/engine/src/styled/tests/space_trim.rs)
at 29 and 320 px, including nested modes and indentation across nodes.
Check the existing run budget and cancellation after removing large
edge sequences. The WPT integration test compares all 22 spellings
against separately cut text with pinned fonts at 40 and 320 px.
Require identical scenes and RGBA. Repeat the allocation and scene
comparisons above against `6b17fe6`.

For [break-spaces and preserve-breaks nowrap](../decisions/163-space-finish.md),
run `cargo test --offline --locked -p engine --lib -- break_spaces space_replay`
in both profiles. Check exact fits and overflow, closing edges, tab stops,
forced breaks, trimming, cancellation and the run limit. Compare the
five spellings with explicit line breaks in scenes and pixels at 32
and 320 px. Repeat the allocation and scene comparisons against `59ba4df`.

Run `sh tests/module.sh` and `sh tests/build-renderer.sh`, then
`export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"`. Run
`cargo test --offline --locked -p isolator --features embedded --test space_trim`
in both host profiles. Require [guest](../../crates/isolator/tests/space_trim.rs)
and native reply bytes, linked pixels, hit regions and literal controls
to agree under all four masks. Require native and guest agreement for
each new mode on a 4,096-scalar unbreakable word and rejection at 4,097.
Run
`cargo test --offline --locked -p isolator --release --features paint-checkpoint --lib -- --nocapture`
separately. Record both fixed samples or the failure diagnostic.

## Reader acceptance replay

Use `cargo test --locked -p browser acceptance` to check navigation counters,
the independently derived reference-width geometry and retained document
updates. Use `cargo test --locked -p engine --lib malformed_recovery` for
split recovery and budget failures. Compare physical display behavior separately.

Run `cargo test --offline --locked -p engine --lib styled::` for R4.
Check block image size, centering, sibling margins, ID and linked border
hits at both widths. Compare fallback and decoded block advances with a
declared height shorter than the parent line height.
For inline flow, check exact fit and a one-pixel overflow with closing
padding, leading and trailing collapsed spaces, nested decorations across soft
and forced breaks, linked padding, overlapping siblings and post-wrap IDs.
Check opaque nested fill and ink samples with the pinned CPU painter.
Repeat inline layout on one DOM with absent and decoded images. With two
declared sides, compare the link bounds, ID, following text and total
advance at both widths. With one side, check the transition from measured
alt text to the decoded aspect ratio. Never emit an unavailable image index.

## Text spacing

Run the [48 authored pairs and controls](../../tests/compat/text_spacing.md)
for [ADR 231](../decisions/231-text-spacing.md) offline with the cached
Rust 1.88.0 toolchain, one job and incremental builds off. Build the
release guest once. Repeat the tests and Clippy with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --locked --offline -p engine --no-fail-fast
cargo test --locked --offline -p browser -p protocol --no-fail-fast
cargo clippy --locked --offline -p engine --all-targets -- -D warnings
cargo test --locked --offline -p isolator --features embedded,paint-checkpoint --lib --test text_spacing --test overflow_wrap --no-fail-fast -- --test-threads=1 --nocapture
cargo clippy --locked --offline -p isolator --features embedded,paint-checkpoint --lib --test text_spacing -- -D warnings
```

Require the existing 232-byte style, 176-byte declaration, 592-byte
specified style, 88-byte span and 712-byte suspended-line ceilings. In
the guest, block the style element with mask bit zero and the attribute
with bit one. The first link then spans 45 or 30 px and the second
starts at 10 or 0 px and ends at 50 or 25 px. Require 2,048 expanded
letters to paint, 2,049 to fail Layout and a fresh page to match the
original afterwards. Compare ordinary allocations with [cascade](#cascade-costs)
and [short line](#short-line-measurement) probes against `40fff81`.
Record the [paint checkpoints](../decisions/071-paint-checkpoint.md)
separately and never move their offsets here.

## Emergency text wrapping

Use offline Linux with the cached Rust 1.88.0 toolchain, one job
and incremental builds off. Rebuild the release guest once. Run
each host test and strict Clippy command in debug and with `--release`.
Keep the two fixed paint results separate from the new guest tests.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib -- css:: styled:: paint:: --nocapture
cargo test --offline --locked -p engine --test overflow_wrap --test text_align --test mixed_contexts --test wpt -- --nocapture
cargo test --offline --locked -p engine --example viewport-alloc -- --test-threads=1
cargo clippy --offline --locked -p engine --lib --tests --example viewport-alloc -- -D warnings
cargo clippy --offline --locked -p isolator --features paint-checkpoint,cost-probe --lib --test overflow_wrap -- -D warnings
cargo test --offline --locked -p isolator --features paint-checkpoint,cost-probe --lib --test overflow_wrap --no-fail-fast -- --test-threads=1 --nocapture
```

Require the [24 original examples](../../tests/compat/overflow_wrap.md)
and separately the 592 pinned observations. Test complete line sequences,
anchor and link edges, both intrinsic probes, preserved spaces, a full
and a partial float exclusion and a cancelled paint recovered against
literal breaks with the bundled font. Compare total measured bytes for
4,096 letters at five column widths. Repeat the [ordinary allocation
comparison](#box-sizing) against `df839db`. Check style, declaration,
specified and suspended storage independently.

In the [guest](../../crates/isolator/tests/overflow_wrap.rs) require
byte equality with native v4, including refusals. The style element
turns one 44 × 24 px link into two 22 × 24 px slices. The attribute
turns another 60 × 24 px link into two 30 × 24 px slices. Mask bit
zero blocks the first change and bit one blocks the second. Check every
pixel and hit in the 80 × 96 px window and the overlapping 84 rows
after scrolling 12 px. Check 4,095 and 4,096 repeated ones in a 640 px
column against 60 lines of 24 px, Layout rejection at 4,097, depth
255 and 256, Document rejection at 257 and fresh recovery after both.
Record fuel and linear memory separately from the [paint
diagnostics](../decisions/071-paint-checkpoint.md). Never substitute a
diagnostic offset for a fixed observation.

## Table spans

Run the host commands in debug and again with `--release`.

```sh
cargo test --offline --locked -p engine --test table_spans --test table_align --test table_borders
cargo test --offline --locked -p engine --lib -- styled:: css::
cargo clippy --offline --locked -p engine --lib --tests -- -D warnings
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked --release -p isolator --features embedded --test table_spans -- --test-threads=1
```

Require the [24 span, 20 alignment, 16 spacing and 18 collapse cases](../../tests/compat/table_spans.md), pixel
equality with explicit blocks, hits on both sides of each boundary, the
column clamp at 999, 1,000 and 1,001 and the slot budget below and above
its limit followed by a clean replay. Repeat that for a collapsed
256 × 256 grid and one more row. The guest must match native bytes.

## Flexible box layout

Run on offline Linux with Rust 1.88.0, one job and incremental builds
off. Repeat the engine and Clippy commands with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib --test flex_layout --test box_limits --test box_sizing --test mixed_contexts --test table_spans --test table_align --test table_borders --test text_spacing --test wpt
cargo clippy --offline --locked -p engine --lib --tests -- -D warnings
cargo clippy --offline --locked -p isolator --features embedded --test flex_layout -- -D warnings
cargo test --offline --locked --release -p isolator --features embedded --test flex_layout --test box_limits --test table_spans --test flex --test grid --test mixed_contexts -- --test-threads=1
```

Require every [original fragment](../../tests/compat/flex_layout.md) and
separately the pinned observations. Record the two fixed
[paint pauses](../decisions/071-paint-checkpoint.md) as measured. Never
move a sample offset to pass them.

## Item order

Run `cargo test --locked --offline -p engine --test item_order --test flex_layout --test grid_tracks`
and the existing guest flex and grid cases with the rebuilt module.
[Native checks](../../crates/engine/tests/item_order.rs) compare item
coordinates, link indices, text order, paint, overlap and the owner of a
duplicate target. The 600-item case checks every run and destination.
[Flex](../../crates/isolator/tests/flex_layout.rs) and
[grid](../../crates/isolator/tests/grid_tracks.rs) compare the whole guest
reply and every visible pixel and link under all four author style masks.

## Explicit grid tracks

Run on offline Linux with Rust 1.88.0, one job and incremental builds
off. Repeat the engine and Clippy commands with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib --test grid_tracks --test flex_layout --test box_limits --test mixed_contexts --test table_spans --test wpt
cargo clippy --offline --locked -p engine --lib --tests -- -D warnings
cargo clippy --offline --locked -p isolator --features embedded --test grid_tracks -- -D warnings
cargo test --offline --locked --release -p isolator --features embedded --test grid_tracks --test grid --test flex_layout --test flex --test mixed_contexts -- --test-threads=1
```

Require every [original fragment](../../tests/compat/grid_tracks.md) and
separately the pinned observations. [Unit tests](../../crates/engine/src/styled/tracks/tests.rs)
compare placement with a cell-by-cell search and fractions with the
specified restarts, and check the slot budget on both sides of its limit.

## HTML defaults

Run on offline Linux with Rust 1.88.0, one job and incremental builds
off. Repeat the engine and Clippy commands with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib --test html_defaults --test table_spans --test table_align --test table_borders --test box_effects --test mixed_contexts --test wpt
cargo clippy --offline --locked -p engine --lib --tests -- -D warnings
cargo clippy --offline --locked -p isolator --features embedded --test html_defaults --test table_spans --test structural -- -D warnings
cargo test --offline --locked --release -p isolator --features embedded --test html_defaults --test table_spans --test table --test structural -- --test-threads=1
```

Require every [original pair](../../tests/compat/html_defaults.md). The
[page check](../../crates/engine/tests/html_defaults/page.rs) has the shape of
the [first candidate](../first-load.md#candidate-first-page) with its own
text and sheet. It shows nothing about the live page itself.

## HTML tree

Run on offline Linux with Rust 1.88.0, one job and incremental builds
off. Repeat the engine and Clippy commands with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib --test html_tree --test html_defaults --test table_spans --test table_align --test table_borders
cargo clippy --offline --locked -p engine --lib --tests -- -D warnings
cargo clippy --offline --locked -p isolator --features embedded --test html_tree -- -D warnings
cargo test --offline --locked --release -p isolator --features embedded --test html_tree --test html_defaults --test table_spans --test table --test structural -- --test-threads=1
```

Require every [original pair](../../tests/compat/html_tree.md) and
[hand-written tree](../../crates/engine/src/html/tree/tests.rs). The
[bounds](../../crates/engine/src/html/tree/tests/bounds.rs) parse 3,000
generated token sequences and check after every token that each recorded depth
is the real one. They also test each limit on both sides.

## Foreign content

Run on offline Linux with Rust 1.88.0, one job and incremental builds
off. Repeat the engine and Clippy commands with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine
cargo test --offline --locked -p browser -p protocol -p session -p script
cargo clippy --offline --locked -p engine -p browser -p protocol --lib --tests -- -D warnings
cargo clippy --offline --locked -p isolator --features embedded --test foreign_content -- -D warnings
cargo test --offline --locked --release -p isolator --features embedded --test foreign_content --test html_tree --test html_defaults --test table_spans -- --test-threads=1
```

Require every [original pair](../../tests/compat/foreign_content.md) and
[hand-written tree](../../crates/engine/src/html/tree/tests/foreign.rs). A
drawing of 6,000 shapes must need as many styles and scene items as one of a
single shape. Run the whole engine suite, since a page without a document type
now follows quirks.

## Lists and inline text

Run on offline Linux with Rust 1.88.0, one job and incremental builds
off. Repeat the engine and Clippy commands with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine
cargo clippy --offline --locked -p engine --lib --tests -- -D warnings
cargo clippy --offline --locked -p isolator --features embedded --test list_inline -- -D warnings
cargo test --offline --locked --release -p isolator --features embedded --test list_inline --test html_defaults --test foreign_content -- --test-threads=1
```

Require every [original case](../../tests/compat/list_inline.md). Run the
whole engine suite, since every `li` now has a marker by default.

## Joined margins

Run the [lists commands](#lists-and-inline-text) with `margin_joining` as the
isolator test. Require every [original case](../../tests/compat/margin_joining.md)
and the whole engine suite, since most pages contain nested margins.

## Boxes beside floats

Run the [lists commands](#lists-and-inline-text) with `beside_floats` as the
isolator test, `cargo test --offline --locked -p protocol` and the
[trial replies](shell.md#trial-app-checks). Require every
[original case](../../tests/compat/beside_floats.md).

## Table widths

Run the [lists commands](#lists-and-inline-text) with `table_widths` as the
isolator test. Require every [original case](../../tests/compat/table_widths.md),
the [table spans](../../tests/compat/table_spans.md) and the whole engine suite.
Run `cargo test --locked --offline -p engine --test fixed_tables` for the
[fixed cases](../../tests/compat/table_widths.md#fixed-tables). The same
isolator test covers automatic and fixed tables. Include
`cargo test --locked --offline -p engine --test table_widths --test table_borders`
for [automatic spanning cells](../../tests/compat/table_widths.md#automatic-spanning-cells).

## Page details

Run the [lists commands](#lists-and-inline-text) with `page_details` as the
isolator test. Require every [original case](../../tests/compat/page_details.md),
the form, flex, grid, picture and list suites and the whole engine suite.

## Generated content and box effects

Run on offline Linux with Rust 1.88.0, one job and incremental builds
off. Repeat the engine and Clippy commands with `--release`.

```sh
sh tests/build-renderer.sh
export BROWSER_RENDER_MODULE="$PWD/target/renderer.wasm"
cargo test --offline --locked -p engine --lib --test generated_content --test box_effects --test selector_lists --test text_spacing --test wpt
cargo test --offline --locked -p browser bridge
cargo clippy --offline --locked -p engine -p browser --lib --tests -- -D warnings
cargo clippy --offline --locked -p isolator --features embedded --test generated_content --test box_effects -- -D warnings
cargo test --offline --locked --release -p isolator --features embedded --test generated_content --test box_effects -- --test-threads=1
```

Require every [generated content fragment](../../tests/compat/generated_content.md)
and [box effect pair](../../tests/compat/box_effects.md)
of [ADR 242](../decisions/242-generated-content.md), both document limits
at, below and above their bounds and the marked rows of the frame ABI.
On a Mac also run the native self-test. Its
[projection check](../../crates/platform-macos/TextProjectionChecks.swift)
covers find text, link names and the accessible order of generated text.
Record the [paint pauses](../decisions/071-paint-checkpoint.md) as measured.
Never move a sample offset to pass them.
