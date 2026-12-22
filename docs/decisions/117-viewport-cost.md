# 117 · Retained viewport costs

**M6 · V03–V04 · Offline Linux measurements**

The [first-frame baseline](106-native.md) includes parsing and style
calculation. It stops its resize timer before painting. Those measurements
cannot describe scrolling retained content or distinguish a full reflow
from its subsequent repaint. Keep both experiments separate.

## Timing boundaries

Use one release process per compiled case. Retain the document, styles,
images, painter and 1024 px scene. Use 480 physical rows at scale 1.
Begin each cycle with an untimed top frame. Paint the same scene at a
vertical CSS offset of 257 px or the largest smaller integer that fits.
The generated rows are 20 px tall, so a 257 px shift changes the result.
Then lay out at 320 px and paint that scene at the same offset.

Time the three steps with adjacent monotonic observations. Measure the
total resize within each cycle. Exclude validation and scene destruction.
This leaves the first scroll buffer live while painting the resized
frame. Process peak RSS includes references, construction, allocator
retention and validation. It measures neither signed process limits nor
individual allocations.

## Checks and interpretation

The [example](../../crates/engine/examples/viewport/main.rs) compares
every narrow scene and all three frames to references prepared before
timing. This catches drift during repeated use of one painter. The
reference uses the same engine, so a systematic rendering error can
affect both sides. Keep authored and standards checks separate.

Record display list lengths for paint and derive the reflow traversal
by counting nodes down to the first hidden element on each branch.
These counts describe the current algorithm for these inputs. They
are neither direct counters nor counts of different pixels.

Retain all three warm-ups and exclude them from the statistics. Take
100 measured cycles per process to support descriptive nearest-rank
p95. The median and unscaled median absolute deviation describe typical
cost and spread without censoring pauses. Keep raw observations even
when a host is busy. Repeat on the same build. Use the [paired protocol](../verification.md#comparing-builds)
before attributing any difference to code. No acceptance threshold,
desktop input, IPC, network, display refresh or signed workload here.
