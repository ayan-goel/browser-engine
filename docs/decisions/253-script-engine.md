# 253 · Script engine memory safety

**Adopted · M5 · J01–J03, S01–S04 · 2026-12-25**

[RUSTSEC-2026-0709](https://rustsec.org/advisories/RUSTSEC-2026-0709.html)
reports that rquickjs-sys before 0.15.0 bundles a QuickJS-NG snapshot with
use-after-free and overflow defects that ordinary JavaScript can reach. We
locked 0.14.0. The [local page worker](235-local-file.md) runs scripts from a
file that Ayan picks, so this applied to us. The sandbox around that worker
limits what a hostile page could do, but the engine is its first barrier.

## Update

Move rquickjs, rquickjs-core and rquickjs-sys to 0.15.0. Nothing else in the
lock changes. The archives came from crates.io over HTTPS, and the API, the
index and the downloaded files gave the same digests.

Do not trust the version that the C code reports. The new crate says 0.18.0,
but its `quickjs.c` has the Git blob of upstream commit `70aaed7`, from
2026-11-23. All 253 other source files match that commit except the dated
manual page. The six fixes in the advisory (`b15a5f1`, `b3f3934`, `9520aeb`,
`691775b`, `4589fdb` and `16ae782`) are ancestors of it.

## Later fixes

Upstream fixed more after that snapshot, and no published crate has it. The
[page VM recipe](../../crates/script/reserve/fixes.py) carries four of them:

| Commit | Defect | Why it matters here |
| --- | --- | --- |
| `c4336a8` | `Error.stackTraceLimit` forgot the value it replaced | A loop adds references without using heap. A wrapped 32-bit count frees a live object |
| `07e30aa` | A stack hook that is not callable was kept on every trace | As above |
| `0ee846d` | A failed string conversion kept its value | As above, under memory pressure |
| `af108c8` | A `then` getter could resume an async generator twice | Next to a defect in the advisory |

The other later engine commits change messages, a non-security error type,
optional features, embedder hooks or promises that never settle. An optional
build flag, `ba8db47`, makes reference counts saturate. It is a large patch
and is left for the next crate release.

## Fewer entry points

[Sealing](../../crates/script/src/runtime/seal.js) runs before any page
script and removes `eval`, the four function constructors, SharedArrayBuffer,
Atomics and the three stack hooks. WeakRef and FinalizationRegistry were never
installed. Proxy was already captured by the dataset binding and removed.
The patched page VM also refuses in C to compile any string for a script, at
the one function that all four routes share. Two of the six defects needed
direct eval. RegExp, Date and JSON were never installed.

A [walk](../../crates/script/src/runtime/surface.js) over every object that a
script can reach checks this, and [66 global names](../../crates/script/fixtures/globals.txt)
are pinned. The ones with most native code are Map, Set, typed arrays with
DataView, Promise, BigInt, iterators and generators. A page that needs `eval`
or a function constructor gets an ordinary error and continues.

## Guards

The [source guard](../../tests/script_engine.py) refuses a locked engine below
the advisory's floor, a second engine or a patched copy that lags behind the
lock. The audit inventory had covered five roles and not the script worker,
so no review compared its engine with advisories. It is the sixth role now.

rquickjs 0.15.0 removed the call that runs one job. Its replacement drains the
queue, which would skip our step limit and the check after each job. One
[reviewed module](../../crates/script/src/runtime/step.rs) makes that call
directly. It is the only unsafe code in the ordinary worker.

## Alternatives

- **Turn Open File off until a release has every fix.** Safest, but the four
  later fixes are small and can be tested here.
- **Bundle upstream main.** It has all fixes and a month of unreviewed work.
- **Remove typed arrays too.** This would drop much native code. Memory limit
  tests use them and pages may expect them. Reconsider with the next advisory.

## Limits

A test can show that these cases keep memory valid, not that the engine is
free of defects. Treat the worker as compromised by any page and keep its
sandbox, limits and single document. The ordinary worker has compiled scripts
only and does not carry the four later fixes. Drop each one when a release
contains it. The recipe stops on source it does not recognize.

[ADR 275](275-inline-worker.md) adds an offline one-shot executable and frame checks without connecting it to the browser.
