# 106 · Native baseline replay

**M6 · V03 · 2026-12-22 · Offline**

Keep the [native release example](../../benchmarks/README.md) fixed and
recompute statistics outside the timed process. Preserve warm-ups but
exclude them from all medians. A second run of the same revision exposes
variation that a single summary hides. Two runs cannot attribute a change
to code. For a speed claim use [paired builds](../verification.md#comparing-builds).

| Case | Median frame ms A / B | Frame MAD ms A / B | Median reflow ms A / B | Process peak MiB A / B |
| --- | --- | --- | --- | --- |
| Index | 3.545 / 6.947 | 1.289 / 2.821 | 0.178 / 0.189 | 8.00 / 7.74 |
| Guide | 2.705 / 4.991 | 0.048 / 1.260 | 0.102 / 0.089 | 7.65 / 7.62 |
| Color | 3.108 / 6.938 | 0.186 / 3.951 | 0.110 / 0.137 | 7.75 / 7.88 |
| 1,000 | 0.639 / 5.010 | 0.028 / 4.368 | 0.153 / 0.197 | 8.35 / 8.35 |
| 10,000 | 7.920 / 20.068 | 0.555 / 8.331 | 3.290 / 9.441 | 17.28 / 17.52 |
| 100,000 | 137.665 / 158.138 | 34.735 / 50.418 | 63.214 / 77.277 | 90.87 / 89.97 |

[Run A](../../benchmarks/results/linux-258b29d-a.txt) and
[run B](../../benchmarks/results/linux-258b29d-b.txt) used Linux on a
shared four-CPU VM with concurrent work. Even the one-minute starting
loads exceeded four. The 1,000-node median differed by almost eightfold.
Retain this as a noisy control. Do not choose the faster run or establish
a threshold from either. The largest input exceeds the renderer's HTML
limit. No signed service, interaction, network or UI time is included.
Collect Apple Silicon observations separately.
